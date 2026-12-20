# Записи 1940001–1941000

[По модулям](README.md) · [Предыдущий том](symbols-1940.md) · [Следующий том](symbols-1942.md)

<a id="sym-1940001"></a>

## SteamAPI_ISteamMatchmaking_GetFavoriteGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 236 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_GetFavoriteGame(ISteamMatchmaking * self,int iGame,AppId_t * pnAppID,uint32 * pnIP,uint16 * pnConnPort,uint16 * pnQueryPort,uint32 * punFlags,uint32 * pRTime32LastPlayedOnServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940002"></a>

## SteamAPI_ISteamMatchmaking_AddFavoriteGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 237 · prototype

```
S_API int SteamAPI_ISteamMatchmaking_AddFavoriteGame(ISteamMatchmaking * self,AppId_t nAppID,uint32 nIP,uint16 nConnPort,uint16 nQueryPort,uint32 unFlags,uint32 rTime32LastPlayedOnServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940003"></a>

## SteamAPI_ISteamMatchmaking_RemoveFavoriteGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 238 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_RemoveFavoriteGame(ISteamMatchmaking * self,AppId_t nAppID,uint32 nIP,uint16 nConnPort,uint16 nQueryPort,uint32 unFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940004"></a>

## SteamAPI_ISteamMatchmaking_RequestLobbyList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 239 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamMatchmaking_RequestLobbyList(ISteamMatchmaking * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940005"></a>

## SteamAPI_ISteamMatchmaking_AddRequestLobbyListStringFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 240 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_AddRequestLobbyListStringFilter(ISteamMatchmaking * self,const char * pchKeyToMatch,const char * pchValueToMatch,ELobbyComparison eComparisonType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940006"></a>

## SteamAPI_ISteamMatchmaking_AddRequestLobbyListNumericalFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 241 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_AddRequestLobbyListNumericalFilter(ISteamMatchmaking * self,const char * pchKeyToMatch,int nValueToMatch,ELobbyComparison eComparisonType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940007"></a>

## SteamAPI_ISteamMatchmaking_AddRequestLobbyListNearValueFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 242 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_AddRequestLobbyListNearValueFilter(ISteamMatchmaking * self,const char * pchKeyToMatch,int nValueToBeCloseTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940008"></a>

## SteamAPI_ISteamMatchmaking_AddRequestLobbyListFilterSlotsAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 243 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_AddRequestLobbyListFilterSlotsAvailable(ISteamMatchmaking * self,int nSlotsAvailable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940009"></a>

## SteamAPI_ISteamMatchmaking_AddRequestLobbyListDistanceFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 244 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_AddRequestLobbyListDistanceFilter(ISteamMatchmaking * self,ELobbyDistanceFilter eLobbyDistanceFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940010"></a>

## SteamAPI_ISteamMatchmaking_AddRequestLobbyListResultCountFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 245 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_AddRequestLobbyListResultCountFilter(ISteamMatchmaking * self,int cMaxResults)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940011"></a>

## SteamAPI_ISteamMatchmaking_AddRequestLobbyListCompatibleMembersFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 246 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_AddRequestLobbyListCompatibleMembersFilter(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940012"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 247 · prototype

```
S_API uint64_steamid SteamAPI_ISteamMatchmaking_GetLobbyByIndex(ISteamMatchmaking * self,int iLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940013"></a>

## SteamAPI_ISteamMatchmaking_CreateLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 248 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamMatchmaking_CreateLobby(ISteamMatchmaking * self,ELobbyType eLobbyType,int cMaxMembers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940014"></a>

## SteamAPI_ISteamMatchmaking_JoinLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 249 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamMatchmaking_JoinLobby(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940015"></a>

## SteamAPI_ISteamMatchmaking_LeaveLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 250 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_LeaveLobby(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940016"></a>

## SteamAPI_ISteamMatchmaking_InviteUserToLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 251 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_InviteUserToLobby(ISteamMatchmaking * self,uint64_steamid steamIDLobby,uint64_steamid steamIDInvitee)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940017"></a>

## SteamAPI_ISteamMatchmaking_GetNumLobbyMembers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 252 · prototype

```
S_API int SteamAPI_ISteamMatchmaking_GetNumLobbyMembers(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940018"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyMemberByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 253 · prototype

```
S_API uint64_steamid SteamAPI_ISteamMatchmaking_GetLobbyMemberByIndex(ISteamMatchmaking * self,uint64_steamid steamIDLobby,int iMember)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940019"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 254 · prototype

```
S_API const char * SteamAPI_ISteamMatchmaking_GetLobbyData(ISteamMatchmaking * self,uint64_steamid steamIDLobby,const char * pchKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940020"></a>

## SteamAPI_ISteamMatchmaking_SetLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 255 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_SetLobbyData(ISteamMatchmaking * self,uint64_steamid steamIDLobby,const char * pchKey,const char * pchValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940021"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyDataCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 256 · prototype

```
S_API int SteamAPI_ISteamMatchmaking_GetLobbyDataCount(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940022"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyDataByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 257 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_GetLobbyDataByIndex(ISteamMatchmaking * self,uint64_steamid steamIDLobby,int iLobbyData,char * pchKey,int cchKeyBufferSize,char * pchValue,int cchValueBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940023"></a>

## SteamAPI_ISteamMatchmaking_DeleteLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 258 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_DeleteLobbyData(ISteamMatchmaking * self,uint64_steamid steamIDLobby,const char * pchKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940024"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyMemberData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 259 · prototype

```
S_API const char * SteamAPI_ISteamMatchmaking_GetLobbyMemberData(ISteamMatchmaking * self,uint64_steamid steamIDLobby,uint64_steamid steamIDUser,const char * pchKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940025"></a>

## SteamAPI_ISteamMatchmaking_SetLobbyMemberData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 260 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_SetLobbyMemberData(ISteamMatchmaking * self,uint64_steamid steamIDLobby,const char * pchKey,const char * pchValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940026"></a>

## SteamAPI_ISteamMatchmaking_SendLobbyChatMsg

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 261 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_SendLobbyChatMsg(ISteamMatchmaking * self,uint64_steamid steamIDLobby,const void * pvMsgBody,int cubMsgBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940027"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyChatEntry

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 262 · prototype

```
S_API int SteamAPI_ISteamMatchmaking_GetLobbyChatEntry(ISteamMatchmaking * self,uint64_steamid steamIDLobby,int iChatID,CSteamID * pSteamIDUser,void * pvData,int cubData,EChatEntryType * peChatEntryType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940028"></a>

## SteamAPI_ISteamMatchmaking_RequestLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 263 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_RequestLobbyData(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940029"></a>

## SteamAPI_ISteamMatchmaking_SetLobbyGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 264 · prototype

```
S_API void SteamAPI_ISteamMatchmaking_SetLobbyGameServer(ISteamMatchmaking * self,uint64_steamid steamIDLobby,uint32 unGameServerIP,uint16 unGameServerPort,uint64_steamid steamIDGameServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940030"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 265 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_GetLobbyGameServer(ISteamMatchmaking * self,uint64_steamid steamIDLobby,uint32 * punGameServerIP,uint16 * punGameServerPort,CSteamID * psteamIDGameServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940031"></a>

## SteamAPI_ISteamMatchmaking_SetLobbyMemberLimit

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 266 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_SetLobbyMemberLimit(ISteamMatchmaking * self,uint64_steamid steamIDLobby,int cMaxMembers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940032"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyMemberLimit

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 267 · prototype

```
S_API int SteamAPI_ISteamMatchmaking_GetLobbyMemberLimit(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940033"></a>

## SteamAPI_ISteamMatchmaking_SetLobbyType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 268 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_SetLobbyType(ISteamMatchmaking * self,uint64_steamid steamIDLobby,ELobbyType eLobbyType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940034"></a>

## SteamAPI_ISteamMatchmaking_SetLobbyJoinable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 269 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_SetLobbyJoinable(ISteamMatchmaking * self,uint64_steamid steamIDLobby,bool bLobbyJoinable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940035"></a>

## SteamAPI_ISteamMatchmaking_GetLobbyOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 270 · prototype

```
S_API uint64_steamid SteamAPI_ISteamMatchmaking_GetLobbyOwner(ISteamMatchmaking * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940036"></a>

## SteamAPI_ISteamMatchmaking_SetLobbyOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 271 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_SetLobbyOwner(ISteamMatchmaking * self,uint64_steamid steamIDLobby,uint64_steamid steamIDNewOwner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940037"></a>

## SteamAPI_ISteamMatchmaking_SetLinkedLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 272 · prototype

```
S_API bool SteamAPI_ISteamMatchmaking_SetLinkedLobby(ISteamMatchmaking * self,uint64_steamid steamIDLobby,uint64_steamid steamIDLobbyDependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940038"></a>

## SteamAPI_ISteamMatchmakingServerListResponse_ServerResponded

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 275 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServerListResponse_ServerResponded(ISteamMatchmakingServerListResponse * self,HServerListRequest hRequest,int iServer)
```

Комментарий исходника

```
ISteamMatchmakingServerListResponse
```

<a id="sym-1940039"></a>

## SteamAPI_ISteamMatchmakingServerListResponse_ServerFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 276 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServerListResponse_ServerFailedToRespond(ISteamMatchmakingServerListResponse * self,HServerListRequest hRequest,int iServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940040"></a>

## SteamAPI_ISteamMatchmakingServerListResponse_RefreshComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 277 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServerListResponse_RefreshComplete(ISteamMatchmakingServerListResponse * self,HServerListRequest hRequest,EMatchMakingServerResponse response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940041"></a>

## SteamAPI_ISteamMatchmakingPingResponse_ServerResponded

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 280 · prototype

```
S_API void SteamAPI_ISteamMatchmakingPingResponse_ServerResponded(ISteamMatchmakingPingResponse * self,gameserveritem_t & server)
```

Комментарий исходника

```
ISteamMatchmakingPingResponse
```

<a id="sym-1940042"></a>

## SteamAPI_ISteamMatchmakingPingResponse_ServerFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 281 · prototype

```
S_API void SteamAPI_ISteamMatchmakingPingResponse_ServerFailedToRespond(ISteamMatchmakingPingResponse * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940043"></a>

## SteamAPI_ISteamMatchmakingPlayersResponse_AddPlayerToList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 284 · prototype

```
S_API void SteamAPI_ISteamMatchmakingPlayersResponse_AddPlayerToList(ISteamMatchmakingPlayersResponse * self,const char * pchName,int nScore,float flTimePlayed)
```

Комментарий исходника

```
ISteamMatchmakingPlayersResponse
```

<a id="sym-1940044"></a>

## SteamAPI_ISteamMatchmakingPlayersResponse_PlayersFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 285 · prototype

```
S_API void SteamAPI_ISteamMatchmakingPlayersResponse_PlayersFailedToRespond(ISteamMatchmakingPlayersResponse * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940045"></a>

## SteamAPI_ISteamMatchmakingPlayersResponse_PlayersRefreshComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 286 · prototype

```
S_API void SteamAPI_ISteamMatchmakingPlayersResponse_PlayersRefreshComplete(ISteamMatchmakingPlayersResponse * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940046"></a>

## SteamAPI_ISteamMatchmakingRulesResponse_RulesResponded

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 289 · prototype

```
S_API void SteamAPI_ISteamMatchmakingRulesResponse_RulesResponded(ISteamMatchmakingRulesResponse * self,const char * pchRule,const char * pchValue)
```

Комментарий исходника

```
ISteamMatchmakingRulesResponse
```

<a id="sym-1940047"></a>

## SteamAPI_ISteamMatchmakingRulesResponse_RulesFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 290 · prototype

```
S_API void SteamAPI_ISteamMatchmakingRulesResponse_RulesFailedToRespond(ISteamMatchmakingRulesResponse * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940048"></a>

## SteamAPI_ISteamMatchmakingRulesResponse_RulesRefreshComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 291 · prototype

```
S_API void SteamAPI_ISteamMatchmakingRulesResponse_RulesRefreshComplete(ISteamMatchmakingRulesResponse * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940049"></a>

## SteamAPI_SteamMatchmakingServers_v002

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 296 · prototype

```
S_API ISteamMatchmakingServers * SteamAPI_SteamMatchmakingServers_v002()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940050"></a>

## SteamAPI_SteamMatchmakingServers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 298 · function

```
ISteamMatchmakingServers * SteamAPI_SteamMatchmakingServers()
```

Возвращает результат SteamAPI_SteamMatchmakingServers_v002 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает SteamAPI_SteamMatchmakingServers_v002()
```

<a id="sym-1940051"></a>

## SteamAPI_ISteamMatchmakingServers_RequestInternetServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 299 · prototype

```
S_API HServerListRequest SteamAPI_ISteamMatchmakingServers_RequestInternetServerList(ISteamMatchmakingServers * self,AppId_t iApp,MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940052"></a>

## SteamAPI_ISteamMatchmakingServers_RequestLANServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 300 · prototype

```
S_API HServerListRequest SteamAPI_ISteamMatchmakingServers_RequestLANServerList(ISteamMatchmakingServers * self,AppId_t iApp,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940053"></a>

## SteamAPI_ISteamMatchmakingServers_RequestFriendsServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 301 · prototype

```
S_API HServerListRequest SteamAPI_ISteamMatchmakingServers_RequestFriendsServerList(ISteamMatchmakingServers * self,AppId_t iApp,MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940054"></a>

## SteamAPI_ISteamMatchmakingServers_RequestFavoritesServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 302 · prototype

```
S_API HServerListRequest SteamAPI_ISteamMatchmakingServers_RequestFavoritesServerList(ISteamMatchmakingServers * self,AppId_t iApp,MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940055"></a>

## SteamAPI_ISteamMatchmakingServers_RequestHistoryServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 303 · prototype

```
S_API HServerListRequest SteamAPI_ISteamMatchmakingServers_RequestHistoryServerList(ISteamMatchmakingServers * self,AppId_t iApp,MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940056"></a>

## SteamAPI_ISteamMatchmakingServers_RequestSpectatorServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 304 · prototype

```
S_API HServerListRequest SteamAPI_ISteamMatchmakingServers_RequestSpectatorServerList(ISteamMatchmakingServers * self,AppId_t iApp,MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940057"></a>

## SteamAPI_ISteamMatchmakingServers_ReleaseRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 305 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServers_ReleaseRequest(ISteamMatchmakingServers * self,HServerListRequest hServerListRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940058"></a>

## SteamAPI_ISteamMatchmakingServers_GetServerDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 306 · prototype

```
S_API gameserveritem_t * SteamAPI_ISteamMatchmakingServers_GetServerDetails(ISteamMatchmakingServers * self,HServerListRequest hRequest,int iServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940059"></a>

## SteamAPI_ISteamMatchmakingServers_CancelQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 307 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServers_CancelQuery(ISteamMatchmakingServers * self,HServerListRequest hRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940060"></a>

## SteamAPI_ISteamMatchmakingServers_RefreshQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 308 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServers_RefreshQuery(ISteamMatchmakingServers * self,HServerListRequest hRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940061"></a>

## SteamAPI_ISteamMatchmakingServers_IsRefreshing

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 309 · prototype

```
S_API bool SteamAPI_ISteamMatchmakingServers_IsRefreshing(ISteamMatchmakingServers * self,HServerListRequest hRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940062"></a>

## SteamAPI_ISteamMatchmakingServers_GetServerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 310 · prototype

```
S_API int SteamAPI_ISteamMatchmakingServers_GetServerCount(ISteamMatchmakingServers * self,HServerListRequest hRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940063"></a>

## SteamAPI_ISteamMatchmakingServers_RefreshServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 311 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServers_RefreshServer(ISteamMatchmakingServers * self,HServerListRequest hRequest,int iServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940064"></a>

## SteamAPI_ISteamMatchmakingServers_PingServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 312 · prototype

```
S_API HServerQuery SteamAPI_ISteamMatchmakingServers_PingServer(ISteamMatchmakingServers * self,uint32 unIP,uint16 usPort,ISteamMatchmakingPingResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940065"></a>

## SteamAPI_ISteamMatchmakingServers_PlayerDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 313 · prototype

```
S_API HServerQuery SteamAPI_ISteamMatchmakingServers_PlayerDetails(ISteamMatchmakingServers * self,uint32 unIP,uint16 usPort,ISteamMatchmakingPlayersResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940066"></a>

## SteamAPI_ISteamMatchmakingServers_ServerRules

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 314 · prototype

```
S_API HServerQuery SteamAPI_ISteamMatchmakingServers_ServerRules(ISteamMatchmakingServers * self,uint32 unIP,uint16 usPort,ISteamMatchmakingRulesResponse * pRequestServersResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940067"></a>

## SteamAPI_ISteamMatchmakingServers_CancelServerQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 315 · prototype

```
S_API void SteamAPI_ISteamMatchmakingServers_CancelServerQuery(ISteamMatchmakingServers * self,HServerQuery hServerQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940068"></a>

## SteamAPI_SteamParties_v002

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 320 · prototype

```
S_API ISteamParties * SteamAPI_SteamParties_v002()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940069"></a>

## SteamAPI_SteamParties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 322 · function

```
ISteamParties * SteamAPI_SteamParties()
```

Возвращает результат SteamAPI_SteamParties_v002 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает SteamAPI_SteamParties_v002()
```

<a id="sym-1940070"></a>

## SteamAPI_ISteamParties_GetNumActiveBeacons

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 323 · prototype

```
S_API uint32 SteamAPI_ISteamParties_GetNumActiveBeacons(ISteamParties * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940071"></a>

## SteamAPI_ISteamParties_GetBeaconByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 324 · prototype

```
S_API PartyBeaconID_t SteamAPI_ISteamParties_GetBeaconByIndex(ISteamParties * self,uint32 unIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940072"></a>

## SteamAPI_ISteamParties_GetBeaconDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 325 · prototype

```
S_API bool SteamAPI_ISteamParties_GetBeaconDetails(ISteamParties * self,PartyBeaconID_t ulBeaconID,CSteamID * pSteamIDBeaconOwner,SteamPartyBeaconLocation_t * pLocation,char * pchMetadata,int cchMetadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940073"></a>

## SteamAPI_ISteamParties_JoinParty

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 326 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamParties_JoinParty(ISteamParties * self,PartyBeaconID_t ulBeaconID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940074"></a>

## SteamAPI_ISteamParties_GetNumAvailableBeaconLocations

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 327 · prototype

```
S_API bool SteamAPI_ISteamParties_GetNumAvailableBeaconLocations(ISteamParties * self,uint32 * puNumLocations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940075"></a>

## SteamAPI_ISteamParties_GetAvailableBeaconLocations

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 328 · prototype

```
S_API bool SteamAPI_ISteamParties_GetAvailableBeaconLocations(ISteamParties * self,SteamPartyBeaconLocation_t * pLocationList,uint32 uMaxNumLocations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940076"></a>

## SteamAPI_ISteamParties_CreateBeacon

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 329 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamParties_CreateBeacon(ISteamParties * self,uint32 unOpenSlots,SteamPartyBeaconLocation_t * pBeaconLocation,const char * pchConnectString,const char * pchMetadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940077"></a>

## SteamAPI_ISteamParties_OnReservationCompleted

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 330 · prototype

```
S_API void SteamAPI_ISteamParties_OnReservationCompleted(ISteamParties * self,PartyBeaconID_t ulBeacon,uint64_steamid steamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940078"></a>

## SteamAPI_ISteamParties_CancelReservation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 331 · prototype

```
S_API void SteamAPI_ISteamParties_CancelReservation(ISteamParties * self,PartyBeaconID_t ulBeacon,uint64_steamid steamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940079"></a>

## SteamAPI_ISteamParties_ChangeNumOpenSlots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 332 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamParties_ChangeNumOpenSlots(ISteamParties * self,PartyBeaconID_t ulBeacon,uint32 unOpenSlots)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940080"></a>

## SteamAPI_ISteamParties_DestroyBeacon

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 333 · prototype

```
S_API bool SteamAPI_ISteamParties_DestroyBeacon(ISteamParties * self,PartyBeaconID_t ulBeacon)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940081"></a>

## SteamAPI_ISteamParties_GetBeaconLocationData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 334 · prototype

```
S_API bool SteamAPI_ISteamParties_GetBeaconLocationData(ISteamParties * self,SteamPartyBeaconLocation_t BeaconLocation,ESteamPartyBeaconLocationData eData,char * pchDataStringOut,int cchDataStringOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940082"></a>

## SteamAPI_SteamRemoteStorage_v016

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 339 · prototype

```
S_API ISteamRemoteStorage * SteamAPI_SteamRemoteStorage_v016()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940083"></a>

## SteamAPI_SteamRemoteStorage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 341 · function

```
ISteamRemoteStorage * SteamAPI_SteamRemoteStorage()
```

Возвращает результат SteamAPI_SteamRemoteStorage_v016 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает SteamAPI_SteamRemoteStorage_v016()
```

<a id="sym-1940084"></a>

## SteamAPI_ISteamRemoteStorage_FileWrite

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 342 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileWrite(ISteamRemoteStorage * self,const char * pchFile,const void * pvData,int32 cubData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940085"></a>

## SteamAPI_ISteamRemoteStorage_FileRead

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 343 · prototype

```
S_API int32 SteamAPI_ISteamRemoteStorage_FileRead(ISteamRemoteStorage * self,const char * pchFile,void * pvData,int32 cubDataToRead)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940086"></a>

## SteamAPI_ISteamRemoteStorage_FileWriteAsync

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 344 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_FileWriteAsync(ISteamRemoteStorage * self,const char * pchFile,const void * pvData,uint32 cubData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940087"></a>

## SteamAPI_ISteamRemoteStorage_FileReadAsync

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 345 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_FileReadAsync(ISteamRemoteStorage * self,const char * pchFile,uint32 nOffset,uint32 cubToRead)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940088"></a>

## SteamAPI_ISteamRemoteStorage_FileReadAsyncComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 346 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileReadAsyncComplete(ISteamRemoteStorage * self,SteamAPICall_t hReadCall,void * pvBuffer,uint32 cubToRead)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940089"></a>

## SteamAPI_ISteamRemoteStorage_FileForget

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 347 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileForget(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940090"></a>

## SteamAPI_ISteamRemoteStorage_FileDelete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 348 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileDelete(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940091"></a>

## SteamAPI_ISteamRemoteStorage_FileShare

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 349 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_FileShare(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940092"></a>

## SteamAPI_ISteamRemoteStorage_SetSyncPlatforms

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 350 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_SetSyncPlatforms(ISteamRemoteStorage * self,const char * pchFile,ERemoteStoragePlatform eRemoteStoragePlatform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940093"></a>

## SteamAPI_ISteamRemoteStorage_FileWriteStreamOpen

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 351 · prototype

```
S_API UGCFileWriteStreamHandle_t SteamAPI_ISteamRemoteStorage_FileWriteStreamOpen(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940094"></a>

## SteamAPI_ISteamRemoteStorage_FileWriteStreamWriteChunk

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 352 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileWriteStreamWriteChunk(ISteamRemoteStorage * self,UGCFileWriteStreamHandle_t writeHandle,const void * pvData,int32 cubData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940095"></a>

## SteamAPI_ISteamRemoteStorage_FileWriteStreamClose

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 353 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileWriteStreamClose(ISteamRemoteStorage * self,UGCFileWriteStreamHandle_t writeHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940096"></a>

## SteamAPI_ISteamRemoteStorage_FileWriteStreamCancel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 354 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileWriteStreamCancel(ISteamRemoteStorage * self,UGCFileWriteStreamHandle_t writeHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940097"></a>

## SteamAPI_ISteamRemoteStorage_FileExists

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 355 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FileExists(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940098"></a>

## SteamAPI_ISteamRemoteStorage_FilePersisted

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 356 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_FilePersisted(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940099"></a>

## SteamAPI_ISteamRemoteStorage_GetFileSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 357 · prototype

```
S_API int32 SteamAPI_ISteamRemoteStorage_GetFileSize(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940100"></a>

## SteamAPI_ISteamRemoteStorage_GetFileTimestamp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 358 · prototype

```
S_API int64 SteamAPI_ISteamRemoteStorage_GetFileTimestamp(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940101"></a>

## SteamAPI_ISteamRemoteStorage_GetSyncPlatforms

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 359 · prototype

```
S_API ERemoteStoragePlatform SteamAPI_ISteamRemoteStorage_GetSyncPlatforms(ISteamRemoteStorage * self,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940102"></a>

## SteamAPI_ISteamRemoteStorage_GetFileCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 360 · prototype

```
S_API int32 SteamAPI_ISteamRemoteStorage_GetFileCount(ISteamRemoteStorage * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940103"></a>

## SteamAPI_ISteamRemoteStorage_GetFileNameAndSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 361 · prototype

```
S_API const char * SteamAPI_ISteamRemoteStorage_GetFileNameAndSize(ISteamRemoteStorage * self,int iFile,int32 * pnFileSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940104"></a>

## SteamAPI_ISteamRemoteStorage_GetQuota

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 362 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_GetQuota(ISteamRemoteStorage * self,uint64 * pnTotalBytes,uint64 * puAvailableBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940105"></a>

## SteamAPI_ISteamRemoteStorage_IsCloudEnabledForAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 363 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_IsCloudEnabledForAccount(ISteamRemoteStorage * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940106"></a>

## SteamAPI_ISteamRemoteStorage_IsCloudEnabledForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 364 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_IsCloudEnabledForApp(ISteamRemoteStorage * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940107"></a>

## SteamAPI_ISteamRemoteStorage_SetCloudEnabledForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 365 · prototype

```
S_API void SteamAPI_ISteamRemoteStorage_SetCloudEnabledForApp(ISteamRemoteStorage * self,bool bEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940108"></a>

## SteamAPI_ISteamRemoteStorage_UGCDownload

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 366 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_UGCDownload(ISteamRemoteStorage * self,UGCHandle_t hContent,uint32 unPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940109"></a>

## SteamAPI_ISteamRemoteStorage_GetUGCDownloadProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 367 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_GetUGCDownloadProgress(ISteamRemoteStorage * self,UGCHandle_t hContent,int32 * pnBytesDownloaded,int32 * pnBytesExpected)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940110"></a>

## SteamAPI_ISteamRemoteStorage_GetUGCDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 368 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_GetUGCDetails(ISteamRemoteStorage * self,UGCHandle_t hContent,AppId_t * pnAppID,char ** ppchName,int32 * pnFileSizeInBytes,CSteamID * pSteamIDOwner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940111"></a>

## SteamAPI_ISteamRemoteStorage_UGCRead

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 369 · prototype

```
S_API int32 SteamAPI_ISteamRemoteStorage_UGCRead(ISteamRemoteStorage * self,UGCHandle_t hContent,void * pvData,int32 cubDataToRead,uint32 cOffset,EUGCReadAction eAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940112"></a>

## SteamAPI_ISteamRemoteStorage_GetCachedUGCCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 370 · prototype

```
S_API int32 SteamAPI_ISteamRemoteStorage_GetCachedUGCCount(ISteamRemoteStorage * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940113"></a>

## SteamAPI_ISteamRemoteStorage_GetCachedUGCHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 371 · prototype

```
S_API UGCHandle_t SteamAPI_ISteamRemoteStorage_GetCachedUGCHandle(ISteamRemoteStorage * self,int32 iCachedContent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940114"></a>

## SteamAPI_ISteamRemoteStorage_PublishWorkshopFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 372 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_PublishWorkshopFile(ISteamRemoteStorage * self,const char * pchFile,const char * pchPreviewFile,AppId_t nConsumerAppId,const char * pchTitle,const char * pchDescription,ERemoteStoragePublishedFileVisibility eVisibility,SteamParamStringArray_t * pTags,EWorkshopFileType eWorkshopFileType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940115"></a>

## SteamAPI_ISteamRemoteStorage_CreatePublishedFileUpdateRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 373 · prototype

```
S_API PublishedFileUpdateHandle_t SteamAPI_ISteamRemoteStorage_CreatePublishedFileUpdateRequest(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940116"></a>

## SteamAPI_ISteamRemoteStorage_UpdatePublishedFileFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 374 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_UpdatePublishedFileFile(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle,const char * pchFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940117"></a>

## SteamAPI_ISteamRemoteStorage_UpdatePublishedFilePreviewFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 375 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_UpdatePublishedFilePreviewFile(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle,const char * pchPreviewFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940118"></a>

## SteamAPI_ISteamRemoteStorage_UpdatePublishedFileTitle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 376 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_UpdatePublishedFileTitle(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle,const char * pchTitle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940119"></a>

## SteamAPI_ISteamRemoteStorage_UpdatePublishedFileDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 377 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_UpdatePublishedFileDescription(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle,const char * pchDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940120"></a>

## SteamAPI_ISteamRemoteStorage_UpdatePublishedFileVisibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 378 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_UpdatePublishedFileVisibility(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle,ERemoteStoragePublishedFileVisibility eVisibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940121"></a>

## SteamAPI_ISteamRemoteStorage_UpdatePublishedFileTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 379 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_UpdatePublishedFileTags(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle,SteamParamStringArray_t * pTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940122"></a>

## SteamAPI_ISteamRemoteStorage_CommitPublishedFileUpdate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 380 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_CommitPublishedFileUpdate(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940123"></a>

## SteamAPI_ISteamRemoteStorage_GetPublishedFileDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 381 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_GetPublishedFileDetails(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId,uint32 unMaxSecondsOld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940124"></a>

## SteamAPI_ISteamRemoteStorage_DeletePublishedFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 382 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_DeletePublishedFile(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940125"></a>

## SteamAPI_ISteamRemoteStorage_EnumerateUserPublishedFiles

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 383 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_EnumerateUserPublishedFiles(ISteamRemoteStorage * self,uint32 unStartIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940126"></a>

## SteamAPI_ISteamRemoteStorage_SubscribePublishedFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 384 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_SubscribePublishedFile(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940127"></a>

## SteamAPI_ISteamRemoteStorage_EnumerateUserSubscribedFiles

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 385 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_EnumerateUserSubscribedFiles(ISteamRemoteStorage * self,uint32 unStartIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940128"></a>

## SteamAPI_ISteamRemoteStorage_UnsubscribePublishedFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 386 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_UnsubscribePublishedFile(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940129"></a>

## SteamAPI_ISteamRemoteStorage_UpdatePublishedFileSetChangeDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 387 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_UpdatePublishedFileSetChangeDescription(ISteamRemoteStorage * self,PublishedFileUpdateHandle_t updateHandle,const char * pchChangeDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940130"></a>

## SteamAPI_ISteamRemoteStorage_GetPublishedItemVoteDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 388 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_GetPublishedItemVoteDetails(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940131"></a>

## SteamAPI_ISteamRemoteStorage_UpdateUserPublishedItemVote

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 389 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_UpdateUserPublishedItemVote(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId,bool bVoteUp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940132"></a>

## SteamAPI_ISteamRemoteStorage_GetUserPublishedItemVoteDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 390 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_GetUserPublishedItemVoteDetails(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940133"></a>

## SteamAPI_ISteamRemoteStorage_EnumerateUserSharedWorkshopFiles

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 391 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_EnumerateUserSharedWorkshopFiles(ISteamRemoteStorage * self,uint64_steamid steamId,uint32 unStartIndex,SteamParamStringArray_t * pRequiredTags,SteamParamStringArray_t * pExcludedTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940134"></a>

## SteamAPI_ISteamRemoteStorage_PublishVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 392 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_PublishVideo(ISteamRemoteStorage * self,EWorkshopVideoProvider eVideoProvider,const char * pchVideoAccount,const char * pchVideoIdentifier,const char * pchPreviewFile,AppId_t nConsumerAppId,const char * pchTitle,const char * pchDescription,ERemoteStoragePublishedFileVisibility eVisibility,SteamParamStringArray_t * pTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940135"></a>

## SteamAPI_ISteamRemoteStorage_SetUserPublishedFileAction

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 393 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_SetUserPublishedFileAction(ISteamRemoteStorage * self,PublishedFileId_t unPublishedFileId,EWorkshopFileAction eAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940136"></a>

## SteamAPI_ISteamRemoteStorage_EnumeratePublishedFilesByUserAction

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 394 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_EnumeratePublishedFilesByUserAction(ISteamRemoteStorage * self,EWorkshopFileAction eAction,uint32 unStartIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940137"></a>

## SteamAPI_ISteamRemoteStorage_EnumeratePublishedWorkshopFiles

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 395 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_EnumeratePublishedWorkshopFiles(ISteamRemoteStorage * self,EWorkshopEnumerationType eEnumerationType,uint32 unStartIndex,uint32 unCount,uint32 unDays,SteamParamStringArray_t * pTags,SteamParamStringArray_t * pUserTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940138"></a>

## SteamAPI_ISteamRemoteStorage_UGCDownloadToLocation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 396 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamRemoteStorage_UGCDownloadToLocation(ISteamRemoteStorage * self,UGCHandle_t hContent,const char * pchLocation,uint32 unPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940139"></a>

## SteamAPI_ISteamRemoteStorage_GetLocalFileChangeCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 397 · prototype

```
S_API int32 SteamAPI_ISteamRemoteStorage_GetLocalFileChangeCount(ISteamRemoteStorage * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940140"></a>

## SteamAPI_ISteamRemoteStorage_GetLocalFileChange

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 398 · prototype

```
S_API const char * SteamAPI_ISteamRemoteStorage_GetLocalFileChange(ISteamRemoteStorage * self,int iFile,ERemoteStorageLocalFileChange * pEChangeType,ERemoteStorageFilePathType * pEFilePathType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940141"></a>

## SteamAPI_ISteamRemoteStorage_BeginFileWriteBatch

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 399 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_BeginFileWriteBatch(ISteamRemoteStorage * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940142"></a>

## SteamAPI_ISteamRemoteStorage_EndFileWriteBatch

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 400 · prototype

```
S_API bool SteamAPI_ISteamRemoteStorage_EndFileWriteBatch(ISteamRemoteStorage * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940143"></a>

## SteamAPI_SteamUserStats_v013

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 405 · prototype

```
S_API ISteamUserStats * SteamAPI_SteamUserStats_v013()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940144"></a>

## SteamAPI_SteamUserStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 407 · function

```
ISteamUserStats * SteamAPI_SteamUserStats()
```

Возвращает результат SteamAPI_SteamUserStats_v013 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–407

```
407 Возвращает SteamAPI_SteamUserStats_v013()
```

<a id="sym-1940145"></a>

## SteamAPI_ISteamUserStats_GetStatInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 408 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetStatInt32(ISteamUserStats * self,const char * pchName,int32 * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940146"></a>

## SteamAPI_ISteamUserStats_GetStatFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 409 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetStatFloat(ISteamUserStats * self,const char * pchName,float * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940147"></a>

## SteamAPI_ISteamUserStats_SetStatInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 410 · prototype

```
S_API bool SteamAPI_ISteamUserStats_SetStatInt32(ISteamUserStats * self,const char * pchName,int32 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940148"></a>

## SteamAPI_ISteamUserStats_SetStatFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 411 · prototype

```
S_API bool SteamAPI_ISteamUserStats_SetStatFloat(ISteamUserStats * self,const char * pchName,float fData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940149"></a>

## SteamAPI_ISteamUserStats_UpdateAvgRateStat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 412 · prototype

```
S_API bool SteamAPI_ISteamUserStats_UpdateAvgRateStat(ISteamUserStats * self,const char * pchName,float flCountThisSession,double dSessionLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940150"></a>

## SteamAPI_ISteamUserStats_GetAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 413 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetAchievement(ISteamUserStats * self,const char * pchName,bool * pbAchieved)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940151"></a>

## SteamAPI_ISteamUserStats_SetAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 414 · prototype

```
S_API bool SteamAPI_ISteamUserStats_SetAchievement(ISteamUserStats * self,const char * pchName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940152"></a>

## SteamAPI_ISteamUserStats_ClearAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 415 · prototype

```
S_API bool SteamAPI_ISteamUserStats_ClearAchievement(ISteamUserStats * self,const char * pchName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940153"></a>

## SteamAPI_ISteamUserStats_GetAchievementAndUnlockTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 416 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetAchievementAndUnlockTime(ISteamUserStats * self,const char * pchName,bool * pbAchieved,uint32 * punUnlockTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940154"></a>

## SteamAPI_ISteamUserStats_StoreStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 417 · prototype

```
S_API bool SteamAPI_ISteamUserStats_StoreStats(ISteamUserStats * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940155"></a>

## SteamAPI_ISteamUserStats_GetAchievementIcon

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 418 · prototype

```
S_API int SteamAPI_ISteamUserStats_GetAchievementIcon(ISteamUserStats * self,const char * pchName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940156"></a>

## SteamAPI_ISteamUserStats_GetAchievementDisplayAttribute

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 419 · prototype

```
S_API const char * SteamAPI_ISteamUserStats_GetAchievementDisplayAttribute(ISteamUserStats * self,const char * pchName,const char * pchKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940157"></a>

## SteamAPI_ISteamUserStats_IndicateAchievementProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 420 · prototype

```
S_API bool SteamAPI_ISteamUserStats_IndicateAchievementProgress(ISteamUserStats * self,const char * pchName,uint32 nCurProgress,uint32 nMaxProgress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940158"></a>

## SteamAPI_ISteamUserStats_GetNumAchievements

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 421 · prototype

```
S_API uint32 SteamAPI_ISteamUserStats_GetNumAchievements(ISteamUserStats * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940159"></a>

## SteamAPI_ISteamUserStats_GetAchievementName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 422 · prototype

```
S_API const char * SteamAPI_ISteamUserStats_GetAchievementName(ISteamUserStats * self,uint32 iAchievement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940160"></a>

## SteamAPI_ISteamUserStats_RequestUserStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 423 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_RequestUserStats(ISteamUserStats * self,uint64_steamid steamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940161"></a>

## SteamAPI_ISteamUserStats_GetUserStatInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 424 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetUserStatInt32(ISteamUserStats * self,uint64_steamid steamIDUser,const char * pchName,int32 * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940162"></a>

## SteamAPI_ISteamUserStats_GetUserStatFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 425 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetUserStatFloat(ISteamUserStats * self,uint64_steamid steamIDUser,const char * pchName,float * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940163"></a>

## SteamAPI_ISteamUserStats_GetUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 426 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetUserAchievement(ISteamUserStats * self,uint64_steamid steamIDUser,const char * pchName,bool * pbAchieved)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940164"></a>

## SteamAPI_ISteamUserStats_GetUserAchievementAndUnlockTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 427 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetUserAchievementAndUnlockTime(ISteamUserStats * self,uint64_steamid steamIDUser,const char * pchName,bool * pbAchieved,uint32 * punUnlockTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940165"></a>

## SteamAPI_ISteamUserStats_ResetAllStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 428 · prototype

```
S_API bool SteamAPI_ISteamUserStats_ResetAllStats(ISteamUserStats * self,bool bAchievementsToo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940166"></a>

## SteamAPI_ISteamUserStats_FindOrCreateLeaderboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 429 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_FindOrCreateLeaderboard(ISteamUserStats * self,const char * pchLeaderboardName,ELeaderboardSortMethod eLeaderboardSortMethod,ELeaderboardDisplayType eLeaderboardDisplayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940167"></a>

## SteamAPI_ISteamUserStats_FindLeaderboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 430 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_FindLeaderboard(ISteamUserStats * self,const char * pchLeaderboardName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940168"></a>

## SteamAPI_ISteamUserStats_GetLeaderboardName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 431 · prototype

```
S_API const char * SteamAPI_ISteamUserStats_GetLeaderboardName(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940169"></a>

## SteamAPI_ISteamUserStats_GetLeaderboardEntryCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 432 · prototype

```
S_API int SteamAPI_ISteamUserStats_GetLeaderboardEntryCount(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940170"></a>

## SteamAPI_ISteamUserStats_GetLeaderboardSortMethod

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 433 · prototype

```
S_API ELeaderboardSortMethod SteamAPI_ISteamUserStats_GetLeaderboardSortMethod(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940171"></a>

## SteamAPI_ISteamUserStats_GetLeaderboardDisplayType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 434 · prototype

```
S_API ELeaderboardDisplayType SteamAPI_ISteamUserStats_GetLeaderboardDisplayType(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940172"></a>

## SteamAPI_ISteamUserStats_DownloadLeaderboardEntries

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 435 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_DownloadLeaderboardEntries(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard,ELeaderboardDataRequest eLeaderboardDataRequest,int nRangeStart,int nRangeEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940173"></a>

## SteamAPI_ISteamUserStats_DownloadLeaderboardEntriesForUsers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 436 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_DownloadLeaderboardEntriesForUsers(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard,CSteamID * prgUsers,int cUsers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940174"></a>

## SteamAPI_ISteamUserStats_GetDownloadedLeaderboardEntry

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 437 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetDownloadedLeaderboardEntry(ISteamUserStats * self,SteamLeaderboardEntries_t hSteamLeaderboardEntries,int index,LeaderboardEntry_t * pLeaderboardEntry,int32 * pDetails,int cDetailsMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940175"></a>

## SteamAPI_ISteamUserStats_UploadLeaderboardScore

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 438 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_UploadLeaderboardScore(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard,ELeaderboardUploadScoreMethod eLeaderboardUploadScoreMethod,int32 nScore,const int32 * pScoreDetails,int cScoreDetailsCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940176"></a>

## SteamAPI_ISteamUserStats_AttachLeaderboardUGC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 439 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_AttachLeaderboardUGC(ISteamUserStats * self,SteamLeaderboard_t hSteamLeaderboard,UGCHandle_t hUGC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940177"></a>

## SteamAPI_ISteamUserStats_GetNumberOfCurrentPlayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 440 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_GetNumberOfCurrentPlayers(ISteamUserStats * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940178"></a>

## SteamAPI_ISteamUserStats_RequestGlobalAchievementPercentages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 441 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_RequestGlobalAchievementPercentages(ISteamUserStats * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940179"></a>

## SteamAPI_ISteamUserStats_GetMostAchievedAchievementInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 442 · prototype

```
S_API int SteamAPI_ISteamUserStats_GetMostAchievedAchievementInfo(ISteamUserStats * self,char * pchName,uint32 unNameBufLen,float * pflPercent,bool * pbAchieved)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940180"></a>

## SteamAPI_ISteamUserStats_GetNextMostAchievedAchievementInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 443 · prototype

```
S_API int SteamAPI_ISteamUserStats_GetNextMostAchievedAchievementInfo(ISteamUserStats * self,int iIteratorPrevious,char * pchName,uint32 unNameBufLen,float * pflPercent,bool * pbAchieved)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940181"></a>

## SteamAPI_ISteamUserStats_GetAchievementAchievedPercent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 444 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetAchievementAchievedPercent(ISteamUserStats * self,const char * pchName,float * pflPercent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940182"></a>

## SteamAPI_ISteamUserStats_RequestGlobalStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 445 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUserStats_RequestGlobalStats(ISteamUserStats * self,int nHistoryDays)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940183"></a>

## SteamAPI_ISteamUserStats_GetGlobalStatInt64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 446 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetGlobalStatInt64(ISteamUserStats * self,const char * pchStatName,int64 * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940184"></a>

## SteamAPI_ISteamUserStats_GetGlobalStatDouble

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 447 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetGlobalStatDouble(ISteamUserStats * self,const char * pchStatName,double * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940185"></a>

## SteamAPI_ISteamUserStats_GetGlobalStatHistoryInt64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 448 · prototype

```
S_API int32 SteamAPI_ISteamUserStats_GetGlobalStatHistoryInt64(ISteamUserStats * self,const char * pchStatName,int64 * pData,uint32 cubData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940186"></a>

## SteamAPI_ISteamUserStats_GetGlobalStatHistoryDouble

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 449 · prototype

```
S_API int32 SteamAPI_ISteamUserStats_GetGlobalStatHistoryDouble(ISteamUserStats * self,const char * pchStatName,double * pData,uint32 cubData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940187"></a>

## SteamAPI_ISteamUserStats_GetAchievementProgressLimitsInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 450 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetAchievementProgressLimitsInt32(ISteamUserStats * self,const char * pchName,int32 * pnMinProgress,int32 * pnMaxProgress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940188"></a>

## SteamAPI_ISteamUserStats_GetAchievementProgressLimitsFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 451 · prototype

```
S_API bool SteamAPI_ISteamUserStats_GetAchievementProgressLimitsFloat(ISteamUserStats * self,const char * pchName,float * pfMinProgress,float * pfMaxProgress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940189"></a>

## SteamAPI_SteamApps_v009

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 456 · prototype

```
S_API ISteamApps * SteamAPI_SteamApps_v009()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940190"></a>

## SteamAPI_SteamApps

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 458 · function

```
ISteamApps * SteamAPI_SteamApps()
```

Возвращает результат SteamAPI_SteamApps_v009 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–458

```
458 Возвращает SteamAPI_SteamApps_v009()
```

<a id="sym-1940191"></a>

## SteamAPI_ISteamApps_BIsSubscribed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 459 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsSubscribed(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940192"></a>

## SteamAPI_ISteamApps_BIsLowViolence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 460 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsLowViolence(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940193"></a>

## SteamAPI_ISteamApps_BIsCybercafe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 461 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsCybercafe(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940194"></a>

## SteamAPI_ISteamApps_BIsVACBanned

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 462 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsVACBanned(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940195"></a>

## SteamAPI_ISteamApps_GetCurrentGameLanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 463 · prototype

```
S_API const char * SteamAPI_ISteamApps_GetCurrentGameLanguage(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940196"></a>

## SteamAPI_ISteamApps_GetAvailableGameLanguages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 464 · prototype

```
S_API const char * SteamAPI_ISteamApps_GetAvailableGameLanguages(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940197"></a>

## SteamAPI_ISteamApps_BIsSubscribedApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 465 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsSubscribedApp(ISteamApps * self,AppId_t appID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940198"></a>

## SteamAPI_ISteamApps_BIsDlcInstalled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 466 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsDlcInstalled(ISteamApps * self,AppId_t appID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940199"></a>

## SteamAPI_ISteamApps_GetEarliestPurchaseUnixTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 467 · prototype

```
S_API uint32 SteamAPI_ISteamApps_GetEarliestPurchaseUnixTime(ISteamApps * self,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940200"></a>

## SteamAPI_ISteamApps_BIsSubscribedFromFreeWeekend

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 468 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsSubscribedFromFreeWeekend(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940201"></a>

## SteamAPI_ISteamApps_GetDLCCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 469 · prototype

```
S_API int SteamAPI_ISteamApps_GetDLCCount(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940202"></a>

## SteamAPI_ISteamApps_BGetDLCDataByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 470 · prototype

```
S_API bool SteamAPI_ISteamApps_BGetDLCDataByIndex(ISteamApps * self,int iDLC,AppId_t * pAppID,bool * pbAvailable,char * pchName,int cchNameBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940203"></a>

## SteamAPI_ISteamApps_InstallDLC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 471 · prototype

```
S_API void SteamAPI_ISteamApps_InstallDLC(ISteamApps * self,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940204"></a>

## SteamAPI_ISteamApps_UninstallDLC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 472 · prototype

```
S_API void SteamAPI_ISteamApps_UninstallDLC(ISteamApps * self,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940205"></a>

## SteamAPI_ISteamApps_RequestAppProofOfPurchaseKey

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 473 · prototype

```
S_API void SteamAPI_ISteamApps_RequestAppProofOfPurchaseKey(ISteamApps * self,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940206"></a>

## SteamAPI_ISteamApps_GetCurrentBetaName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 474 · prototype

```
S_API bool SteamAPI_ISteamApps_GetCurrentBetaName(ISteamApps * self,char * pchName,int cchNameBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940207"></a>

## SteamAPI_ISteamApps_MarkContentCorrupt

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 475 · prototype

```
S_API bool SteamAPI_ISteamApps_MarkContentCorrupt(ISteamApps * self,bool bMissingFilesOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940208"></a>

## SteamAPI_ISteamApps_GetInstalledDepots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 476 · prototype

```
S_API uint32 SteamAPI_ISteamApps_GetInstalledDepots(ISteamApps * self,AppId_t appID,DepotId_t * pvecDepots,uint32 cMaxDepots)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940209"></a>

## SteamAPI_ISteamApps_GetAppInstallDir

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 477 · prototype

```
S_API uint32 SteamAPI_ISteamApps_GetAppInstallDir(ISteamApps * self,AppId_t appID,char * pchFolder,uint32 cchFolderBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940210"></a>

## SteamAPI_ISteamApps_BIsAppInstalled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 478 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsAppInstalled(ISteamApps * self,AppId_t appID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940211"></a>

## SteamAPI_ISteamApps_GetAppOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 479 · prototype

```
S_API uint64_steamid SteamAPI_ISteamApps_GetAppOwner(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940212"></a>

## SteamAPI_ISteamApps_GetLaunchQueryParam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 480 · prototype

```
S_API const char * SteamAPI_ISteamApps_GetLaunchQueryParam(ISteamApps * self,const char * pchKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940213"></a>

## SteamAPI_ISteamApps_GetDlcDownloadProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 481 · prototype

```
S_API bool SteamAPI_ISteamApps_GetDlcDownloadProgress(ISteamApps * self,AppId_t nAppID,uint64 * punBytesDownloaded,uint64 * punBytesTotal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940214"></a>

## SteamAPI_ISteamApps_GetAppBuildId

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 482 · prototype

```
S_API int SteamAPI_ISteamApps_GetAppBuildId(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940215"></a>

## SteamAPI_ISteamApps_RequestAllProofOfPurchaseKeys

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 483 · prototype

```
S_API void SteamAPI_ISteamApps_RequestAllProofOfPurchaseKeys(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940216"></a>

## SteamAPI_ISteamApps_GetFileDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 484 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamApps_GetFileDetails(ISteamApps * self,const char * pszFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940217"></a>

## SteamAPI_ISteamApps_GetLaunchCommandLine

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 485 · prototype

```
S_API int SteamAPI_ISteamApps_GetLaunchCommandLine(ISteamApps * self,char * pszCommandLine,int cubCommandLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940218"></a>

## SteamAPI_ISteamApps_BIsSubscribedFromFamilySharing

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 486 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsSubscribedFromFamilySharing(ISteamApps * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940219"></a>

## SteamAPI_ISteamApps_BIsTimedTrial

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 487 · prototype

```
S_API bool SteamAPI_ISteamApps_BIsTimedTrial(ISteamApps * self,uint32 * punSecondsAllowed,uint32 * punSecondsPlayed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940220"></a>

## SteamAPI_ISteamApps_SetDlcContext

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 488 · prototype

```
S_API bool SteamAPI_ISteamApps_SetDlcContext(ISteamApps * self,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940221"></a>

## SteamAPI_ISteamApps_GetNumBetas

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 489 · prototype

```
S_API int SteamAPI_ISteamApps_GetNumBetas(ISteamApps * self,int * pnAvailable,int * pnPrivate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940222"></a>

## SteamAPI_ISteamApps_GetBetaInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 490 · prototype

```
S_API bool SteamAPI_ISteamApps_GetBetaInfo(ISteamApps * self,int iBetaIndex,uint32 * punFlags,uint32 * punBuildID,char * pchBetaName,int cchBetaName,char * pchDescription,int cchDescription,uint32 * punLastUpdated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940223"></a>

## SteamAPI_ISteamApps_SetActiveBeta

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 491 · prototype

```
S_API bool SteamAPI_ISteamApps_SetActiveBeta(ISteamApps * self,const char * pchBetaName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940224"></a>

## SteamAPI_SteamNetworking_v006

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 496 · prototype

```
S_API ISteamNetworking * SteamAPI_SteamNetworking_v006()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940225"></a>

## SteamAPI_SteamNetworking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 498 · function

```
ISteamNetworking * SteamAPI_SteamNetworking()
```

Возвращает результат SteamAPI_SteamNetworking_v006 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает SteamAPI_SteamNetworking_v006()
```

<a id="sym-1940226"></a>

## SteamAPI_SteamGameServerNetworking_v006

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 501 · prototype

```
S_API ISteamNetworking * SteamAPI_SteamGameServerNetworking_v006()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940227"></a>

## SteamAPI_SteamGameServerNetworking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 503 · function

```
ISteamNetworking * SteamAPI_SteamGameServerNetworking()
```

Возвращает результат SteamAPI_SteamGameServerNetworking_v006 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает SteamAPI_SteamGameServerNetworking_v006()
```

<a id="sym-1940228"></a>

## SteamAPI_ISteamNetworking_SendP2PPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 504 · prototype

```
S_API bool SteamAPI_ISteamNetworking_SendP2PPacket(ISteamNetworking * self,uint64_steamid steamIDRemote,const void * pubData,uint32 cubData,EP2PSend eP2PSendType,int nChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940229"></a>

## SteamAPI_ISteamNetworking_IsP2PPacketAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 505 · prototype

```
S_API bool SteamAPI_ISteamNetworking_IsP2PPacketAvailable(ISteamNetworking * self,uint32 * pcubMsgSize,int nChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940230"></a>

## SteamAPI_ISteamNetworking_ReadP2PPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 506 · prototype

```
S_API bool SteamAPI_ISteamNetworking_ReadP2PPacket(ISteamNetworking * self,void * pubDest,uint32 cubDest,uint32 * pcubMsgSize,CSteamID * psteamIDRemote,int nChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940231"></a>

## SteamAPI_ISteamNetworking_AcceptP2PSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 507 · prototype

```
S_API bool SteamAPI_ISteamNetworking_AcceptP2PSessionWithUser(ISteamNetworking * self,uint64_steamid steamIDRemote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940232"></a>

## SteamAPI_ISteamNetworking_CloseP2PSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 508 · prototype

```
S_API bool SteamAPI_ISteamNetworking_CloseP2PSessionWithUser(ISteamNetworking * self,uint64_steamid steamIDRemote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940233"></a>

## SteamAPI_ISteamNetworking_CloseP2PChannelWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 509 · prototype

```
S_API bool SteamAPI_ISteamNetworking_CloseP2PChannelWithUser(ISteamNetworking * self,uint64_steamid steamIDRemote,int nChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940234"></a>

## SteamAPI_ISteamNetworking_GetP2PSessionState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 510 · prototype

```
S_API bool SteamAPI_ISteamNetworking_GetP2PSessionState(ISteamNetworking * self,uint64_steamid steamIDRemote,P2PSessionState_t * pConnectionState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940235"></a>

## SteamAPI_ISteamNetworking_AllowP2PPacketRelay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 511 · prototype

```
S_API bool SteamAPI_ISteamNetworking_AllowP2PPacketRelay(ISteamNetworking * self,bool bAllow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940236"></a>

## SteamAPI_ISteamNetworking_CreateListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 512 · prototype

```
S_API SNetListenSocket_t SteamAPI_ISteamNetworking_CreateListenSocket(ISteamNetworking * self,int nVirtualP2PPort,SteamIPAddress_t nIP,uint16 nPort,bool bAllowUseOfPacketRelay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940237"></a>

## SteamAPI_ISteamNetworking_CreateP2PConnectionSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 513 · prototype

```
S_API SNetSocket_t SteamAPI_ISteamNetworking_CreateP2PConnectionSocket(ISteamNetworking * self,uint64_steamid steamIDTarget,int nVirtualPort,int nTimeoutSec,bool bAllowUseOfPacketRelay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940238"></a>

## SteamAPI_ISteamNetworking_CreateConnectionSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 514 · prototype

```
S_API SNetSocket_t SteamAPI_ISteamNetworking_CreateConnectionSocket(ISteamNetworking * self,SteamIPAddress_t nIP,uint16 nPort,int nTimeoutSec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940239"></a>

## SteamAPI_ISteamNetworking_DestroySocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 515 · prototype

```
S_API bool SteamAPI_ISteamNetworking_DestroySocket(ISteamNetworking * self,SNetSocket_t hSocket,bool bNotifyRemoteEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940240"></a>

## SteamAPI_ISteamNetworking_DestroyListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 516 · prototype

```
S_API bool SteamAPI_ISteamNetworking_DestroyListenSocket(ISteamNetworking * self,SNetListenSocket_t hSocket,bool bNotifyRemoteEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940241"></a>

## SteamAPI_ISteamNetworking_SendDataOnSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 517 · prototype

```
S_API bool SteamAPI_ISteamNetworking_SendDataOnSocket(ISteamNetworking * self,SNetSocket_t hSocket,void * pubData,uint32 cubData,bool bReliable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940242"></a>

## SteamAPI_ISteamNetworking_IsDataAvailableOnSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 518 · prototype

```
S_API bool SteamAPI_ISteamNetworking_IsDataAvailableOnSocket(ISteamNetworking * self,SNetSocket_t hSocket,uint32 * pcubMsgSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940243"></a>

## SteamAPI_ISteamNetworking_RetrieveDataFromSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 519 · prototype

```
S_API bool SteamAPI_ISteamNetworking_RetrieveDataFromSocket(ISteamNetworking * self,SNetSocket_t hSocket,void * pubDest,uint32 cubDest,uint32 * pcubMsgSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940244"></a>

## SteamAPI_ISteamNetworking_IsDataAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 520 · prototype

```
S_API bool SteamAPI_ISteamNetworking_IsDataAvailable(ISteamNetworking * self,SNetListenSocket_t hListenSocket,uint32 * pcubMsgSize,SNetSocket_t * phSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940245"></a>

## SteamAPI_ISteamNetworking_RetrieveData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 521 · prototype

```
S_API bool SteamAPI_ISteamNetworking_RetrieveData(ISteamNetworking * self,SNetListenSocket_t hListenSocket,void * pubDest,uint32 cubDest,uint32 * pcubMsgSize,SNetSocket_t * phSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940246"></a>

## SteamAPI_ISteamNetworking_GetSocketInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 522 · prototype

```
S_API bool SteamAPI_ISteamNetworking_GetSocketInfo(ISteamNetworking * self,SNetSocket_t hSocket,CSteamID * pSteamIDRemote,int * peSocketStatus,SteamIPAddress_t * punIPRemote,uint16 * punPortRemote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940247"></a>

## SteamAPI_ISteamNetworking_GetListenSocketInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 523 · prototype

```
S_API bool SteamAPI_ISteamNetworking_GetListenSocketInfo(ISteamNetworking * self,SNetListenSocket_t hListenSocket,SteamIPAddress_t * pnIP,uint16 * pnPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940248"></a>

## SteamAPI_ISteamNetworking_GetSocketConnectionType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 524 · prototype

```
S_API ESNetSocketConnectionType SteamAPI_ISteamNetworking_GetSocketConnectionType(ISteamNetworking * self,SNetSocket_t hSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940249"></a>

## SteamAPI_ISteamNetworking_GetMaxPacketSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 525 · prototype

```
S_API int SteamAPI_ISteamNetworking_GetMaxPacketSize(ISteamNetworking * self,SNetSocket_t hSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940250"></a>

## SteamAPI_SteamScreenshots_v003

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 530 · prototype

```
S_API ISteamScreenshots * SteamAPI_SteamScreenshots_v003()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940251"></a>

## SteamAPI_SteamScreenshots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 532 · function

```
ISteamScreenshots * SteamAPI_SteamScreenshots()
```

Возвращает результат SteamAPI_SteamScreenshots_v003 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает SteamAPI_SteamScreenshots_v003()
```

<a id="sym-1940252"></a>

## SteamAPI_ISteamScreenshots_WriteScreenshot

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 533 · prototype

```
S_API ScreenshotHandle SteamAPI_ISteamScreenshots_WriteScreenshot(ISteamScreenshots * self,void * pubRGB,uint32 cubRGB,int nWidth,int nHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940253"></a>

## SteamAPI_ISteamScreenshots_AddScreenshotToLibrary

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 534 · prototype

```
S_API ScreenshotHandle SteamAPI_ISteamScreenshots_AddScreenshotToLibrary(ISteamScreenshots * self,const char * pchFilename,const char * pchThumbnailFilename,int nWidth,int nHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940254"></a>

## SteamAPI_ISteamScreenshots_TriggerScreenshot

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 535 · prototype

```
S_API void SteamAPI_ISteamScreenshots_TriggerScreenshot(ISteamScreenshots * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940255"></a>

## SteamAPI_ISteamScreenshots_HookScreenshots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 536 · prototype

```
S_API void SteamAPI_ISteamScreenshots_HookScreenshots(ISteamScreenshots * self,bool bHook)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940256"></a>

## SteamAPI_ISteamScreenshots_SetLocation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 537 · prototype

```
S_API bool SteamAPI_ISteamScreenshots_SetLocation(ISteamScreenshots * self,ScreenshotHandle hScreenshot,const char * pchLocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940257"></a>

## SteamAPI_ISteamScreenshots_TagUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 538 · prototype

```
S_API bool SteamAPI_ISteamScreenshots_TagUser(ISteamScreenshots * self,ScreenshotHandle hScreenshot,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940258"></a>

## SteamAPI_ISteamScreenshots_TagPublishedFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 539 · prototype

```
S_API bool SteamAPI_ISteamScreenshots_TagPublishedFile(ISteamScreenshots * self,ScreenshotHandle hScreenshot,PublishedFileId_t unPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940259"></a>

## SteamAPI_ISteamScreenshots_IsScreenshotsHooked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 540 · prototype

```
S_API bool SteamAPI_ISteamScreenshots_IsScreenshotsHooked(ISteamScreenshots * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940260"></a>

## SteamAPI_ISteamScreenshots_AddVRScreenshotToLibrary

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 541 · prototype

```
S_API ScreenshotHandle SteamAPI_ISteamScreenshots_AddVRScreenshotToLibrary(ISteamScreenshots * self,EVRScreenshotType eType,const char * pchFilename,const char * pchVRFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940261"></a>

## SteamAPI_SteamMusic_v001

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 546 · prototype

```
S_API ISteamMusic * SteamAPI_SteamMusic_v001()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940262"></a>

## SteamAPI_SteamMusic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 548 · function

```
ISteamMusic * SteamAPI_SteamMusic()
```

Возвращает результат SteamAPI_SteamMusic_v001 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает SteamAPI_SteamMusic_v001()
```

<a id="sym-1940263"></a>

## SteamAPI_ISteamMusic_BIsEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 549 · prototype

```
S_API bool SteamAPI_ISteamMusic_BIsEnabled(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940264"></a>

## SteamAPI_ISteamMusic_BIsPlaying

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 550 · prototype

```
S_API bool SteamAPI_ISteamMusic_BIsPlaying(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940265"></a>

## SteamAPI_ISteamMusic_GetPlaybackStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 551 · prototype

```
S_API AudioPlayback_Status SteamAPI_ISteamMusic_GetPlaybackStatus(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940266"></a>

## SteamAPI_ISteamMusic_Play

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 552 · prototype

```
S_API void SteamAPI_ISteamMusic_Play(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940267"></a>

## SteamAPI_ISteamMusic_Pause

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 553 · prototype

```
S_API void SteamAPI_ISteamMusic_Pause(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940268"></a>

## SteamAPI_ISteamMusic_PlayPrevious

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 554 · prototype

```
S_API void SteamAPI_ISteamMusic_PlayPrevious(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940269"></a>

## SteamAPI_ISteamMusic_PlayNext

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 555 · prototype

```
S_API void SteamAPI_ISteamMusic_PlayNext(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940270"></a>

## SteamAPI_ISteamMusic_SetVolume

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 556 · prototype

```
S_API void SteamAPI_ISteamMusic_SetVolume(ISteamMusic * self,float flVolume)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940271"></a>

## SteamAPI_ISteamMusic_GetVolume

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 557 · prototype

```
S_API float SteamAPI_ISteamMusic_GetVolume(ISteamMusic * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940272"></a>

## SteamAPI_SteamHTTP_v003

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 562 · prototype

```
S_API ISteamHTTP * SteamAPI_SteamHTTP_v003()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940273"></a>

## SteamAPI_SteamHTTP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 564 · function

```
ISteamHTTP * SteamAPI_SteamHTTP()
```

Возвращает результат SteamAPI_SteamHTTP_v003 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–564

```
564 Возвращает SteamAPI_SteamHTTP_v003()
```

<a id="sym-1940274"></a>

## SteamAPI_SteamGameServerHTTP_v003

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 567 · prototype

```
S_API ISteamHTTP * SteamAPI_SteamGameServerHTTP_v003()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940275"></a>

## SteamAPI_SteamGameServerHTTP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 569 · function

```
ISteamHTTP * SteamAPI_SteamGameServerHTTP()
```

Возвращает результат SteamAPI_SteamGameServerHTTP_v003 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает SteamAPI_SteamGameServerHTTP_v003()
```

<a id="sym-1940276"></a>

## SteamAPI_ISteamHTTP_CreateHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 570 · prototype

```
S_API HTTPRequestHandle SteamAPI_ISteamHTTP_CreateHTTPRequest(ISteamHTTP * self,EHTTPMethod eHTTPRequestMethod,const char * pchAbsoluteURL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940277"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestContextValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 571 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestContextValue(ISteamHTTP * self,HTTPRequestHandle hRequest,uint64 ulContextValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940278"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestNetworkActivityTimeout

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 572 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestNetworkActivityTimeout(ISteamHTTP * self,HTTPRequestHandle hRequest,uint32 unTimeoutSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940279"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestHeaderValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 573 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestHeaderValue(ISteamHTTP * self,HTTPRequestHandle hRequest,const char * pchHeaderName,const char * pchHeaderValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940280"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestGetOrPostParameter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 574 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestGetOrPostParameter(ISteamHTTP * self,HTTPRequestHandle hRequest,const char * pchParamName,const char * pchParamValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940281"></a>

## SteamAPI_ISteamHTTP_SendHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 575 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SendHTTPRequest(ISteamHTTP * self,HTTPRequestHandle hRequest,SteamAPICall_t * pCallHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940282"></a>

## SteamAPI_ISteamHTTP_SendHTTPRequestAndStreamResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 576 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SendHTTPRequestAndStreamResponse(ISteamHTTP * self,HTTPRequestHandle hRequest,SteamAPICall_t * pCallHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940283"></a>

## SteamAPI_ISteamHTTP_DeferHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 577 · prototype

```
S_API bool SteamAPI_ISteamHTTP_DeferHTTPRequest(ISteamHTTP * self,HTTPRequestHandle hRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940284"></a>

## SteamAPI_ISteamHTTP_PrioritizeHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 578 · prototype

```
S_API bool SteamAPI_ISteamHTTP_PrioritizeHTTPRequest(ISteamHTTP * self,HTTPRequestHandle hRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940285"></a>

## SteamAPI_ISteamHTTP_GetHTTPResponseHeaderSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 579 · prototype

```
S_API bool SteamAPI_ISteamHTTP_GetHTTPResponseHeaderSize(ISteamHTTP * self,HTTPRequestHandle hRequest,const char * pchHeaderName,uint32 * unResponseHeaderSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940286"></a>

## SteamAPI_ISteamHTTP_GetHTTPResponseHeaderValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 580 · prototype

```
S_API bool SteamAPI_ISteamHTTP_GetHTTPResponseHeaderValue(ISteamHTTP * self,HTTPRequestHandle hRequest,const char * pchHeaderName,uint8 * pHeaderValueBuffer,uint32 unBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940287"></a>

## SteamAPI_ISteamHTTP_GetHTTPResponseBodySize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 581 · prototype

```
S_API bool SteamAPI_ISteamHTTP_GetHTTPResponseBodySize(ISteamHTTP * self,HTTPRequestHandle hRequest,uint32 * unBodySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940288"></a>

## SteamAPI_ISteamHTTP_GetHTTPResponseBodyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 582 · prototype

```
S_API bool SteamAPI_ISteamHTTP_GetHTTPResponseBodyData(ISteamHTTP * self,HTTPRequestHandle hRequest,uint8 * pBodyDataBuffer,uint32 unBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940289"></a>

## SteamAPI_ISteamHTTP_GetHTTPStreamingResponseBodyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 583 · prototype

```
S_API bool SteamAPI_ISteamHTTP_GetHTTPStreamingResponseBodyData(ISteamHTTP * self,HTTPRequestHandle hRequest,uint32 cOffset,uint8 * pBodyDataBuffer,uint32 unBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940290"></a>

## SteamAPI_ISteamHTTP_ReleaseHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 584 · prototype

```
S_API bool SteamAPI_ISteamHTTP_ReleaseHTTPRequest(ISteamHTTP * self,HTTPRequestHandle hRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940291"></a>

## SteamAPI_ISteamHTTP_GetHTTPDownloadProgressPct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 585 · prototype

```
S_API bool SteamAPI_ISteamHTTP_GetHTTPDownloadProgressPct(ISteamHTTP * self,HTTPRequestHandle hRequest,float * pflPercentOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940292"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestRawPostBody

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 586 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestRawPostBody(ISteamHTTP * self,HTTPRequestHandle hRequest,const char * pchContentType,uint8 * pubBody,uint32 unBodyLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940293"></a>

## SteamAPI_ISteamHTTP_CreateCookieContainer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 587 · prototype

```
S_API HTTPCookieContainerHandle SteamAPI_ISteamHTTP_CreateCookieContainer(ISteamHTTP * self,bool bAllowResponsesToModify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940294"></a>

## SteamAPI_ISteamHTTP_ReleaseCookieContainer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 588 · prototype

```
S_API bool SteamAPI_ISteamHTTP_ReleaseCookieContainer(ISteamHTTP * self,HTTPCookieContainerHandle hCookieContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940295"></a>

## SteamAPI_ISteamHTTP_SetCookie

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 589 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetCookie(ISteamHTTP * self,HTTPCookieContainerHandle hCookieContainer,const char * pchHost,const char * pchUrl,const char * pchCookie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940296"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestCookieContainer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 590 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestCookieContainer(ISteamHTTP * self,HTTPRequestHandle hRequest,HTTPCookieContainerHandle hCookieContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940297"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestUserAgentInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 591 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestUserAgentInfo(ISteamHTTP * self,HTTPRequestHandle hRequest,const char * pchUserAgentInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940298"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestRequiresVerifiedCertificate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 592 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestRequiresVerifiedCertificate(ISteamHTTP * self,HTTPRequestHandle hRequest,bool bRequireVerifiedCertificate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940299"></a>

## SteamAPI_ISteamHTTP_SetHTTPRequestAbsoluteTimeoutMS

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 593 · prototype

```
S_API bool SteamAPI_ISteamHTTP_SetHTTPRequestAbsoluteTimeoutMS(ISteamHTTP * self,HTTPRequestHandle hRequest,uint32 unMilliseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940300"></a>

## SteamAPI_ISteamHTTP_GetHTTPRequestWasTimedOut

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 594 · prototype

```
S_API bool SteamAPI_ISteamHTTP_GetHTTPRequestWasTimedOut(ISteamHTTP * self,HTTPRequestHandle hRequest,bool * pbWasTimedOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940301"></a>

## SteamAPI_SteamInput_v006

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 599 · prototype

```
S_API ISteamInput * SteamAPI_SteamInput_v006()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940302"></a>

## SteamAPI_SteamInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 601 · function

```
ISteamInput * SteamAPI_SteamInput()
```

Возвращает результат SteamAPI_SteamInput_v006 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает SteamAPI_SteamInput_v006()
```

<a id="sym-1940303"></a>

## SteamAPI_ISteamInput_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 602 · prototype

```
S_API bool SteamAPI_ISteamInput_Init(ISteamInput * self,bool bExplicitlyCallRunFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940304"></a>

## SteamAPI_ISteamInput_Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 603 · prototype

```
S_API bool SteamAPI_ISteamInput_Shutdown(ISteamInput * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940305"></a>

## SteamAPI_ISteamInput_SetInputActionManifestFilePath

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 604 · prototype

```
S_API bool SteamAPI_ISteamInput_SetInputActionManifestFilePath(ISteamInput * self,const char * pchInputActionManifestAbsolutePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940306"></a>

## SteamAPI_ISteamInput_RunFrame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 605 · prototype

```
S_API void SteamAPI_ISteamInput_RunFrame(ISteamInput * self,bool bReservedValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940307"></a>

## SteamAPI_ISteamInput_BWaitForData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 606 · prototype

```
S_API bool SteamAPI_ISteamInput_BWaitForData(ISteamInput * self,bool bWaitForever,uint32 unTimeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940308"></a>

## SteamAPI_ISteamInput_BNewDataAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 607 · prototype

```
S_API bool SteamAPI_ISteamInput_BNewDataAvailable(ISteamInput * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940309"></a>

## SteamAPI_ISteamInput_GetConnectedControllers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 608 · prototype

```
S_API int SteamAPI_ISteamInput_GetConnectedControllers(ISteamInput * self,InputHandle_t * handlesOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940310"></a>

## SteamAPI_ISteamInput_EnableDeviceCallbacks

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 609 · prototype

```
S_API void SteamAPI_ISteamInput_EnableDeviceCallbacks(ISteamInput * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940311"></a>

## SteamAPI_ISteamInput_EnableActionEventCallbacks

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 610 · prototype

```
S_API void SteamAPI_ISteamInput_EnableActionEventCallbacks(ISteamInput * self,SteamInputActionEventCallbackPointer pCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940312"></a>

## SteamAPI_ISteamInput_GetActionSetHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 611 · prototype

```
S_API InputActionSetHandle_t SteamAPI_ISteamInput_GetActionSetHandle(ISteamInput * self,const char * pszActionSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940313"></a>

## SteamAPI_ISteamInput_ActivateActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 612 · prototype

```
S_API void SteamAPI_ISteamInput_ActivateActionSet(ISteamInput * self,InputHandle_t inputHandle,InputActionSetHandle_t actionSetHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940314"></a>

## SteamAPI_ISteamInput_GetCurrentActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 613 · prototype

```
S_API InputActionSetHandle_t SteamAPI_ISteamInput_GetCurrentActionSet(ISteamInput * self,InputHandle_t inputHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940315"></a>

## SteamAPI_ISteamInput_ActivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 614 · prototype

```
S_API void SteamAPI_ISteamInput_ActivateActionSetLayer(ISteamInput * self,InputHandle_t inputHandle,InputActionSetHandle_t actionSetLayerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940316"></a>

## SteamAPI_ISteamInput_DeactivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 615 · prototype

```
S_API void SteamAPI_ISteamInput_DeactivateActionSetLayer(ISteamInput * self,InputHandle_t inputHandle,InputActionSetHandle_t actionSetLayerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940317"></a>

## SteamAPI_ISteamInput_DeactivateAllActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 616 · prototype

```
S_API void SteamAPI_ISteamInput_DeactivateAllActionSetLayers(ISteamInput * self,InputHandle_t inputHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940318"></a>

## SteamAPI_ISteamInput_GetActiveActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 617 · prototype

```
S_API int SteamAPI_ISteamInput_GetActiveActionSetLayers(ISteamInput * self,InputHandle_t inputHandle,InputActionSetHandle_t * handlesOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940319"></a>

## SteamAPI_ISteamInput_GetDigitalActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 618 · prototype

```
S_API InputDigitalActionHandle_t SteamAPI_ISteamInput_GetDigitalActionHandle(ISteamInput * self,const char * pszActionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940320"></a>

## SteamAPI_ISteamInput_GetDigitalActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 619 · prototype

```
S_API InputDigitalActionData_t SteamAPI_ISteamInput_GetDigitalActionData(ISteamInput * self,InputHandle_t inputHandle,InputDigitalActionHandle_t digitalActionHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940321"></a>

## SteamAPI_ISteamInput_GetDigitalActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 620 · prototype

```
S_API int SteamAPI_ISteamInput_GetDigitalActionOrigins(ISteamInput * self,InputHandle_t inputHandle,InputActionSetHandle_t actionSetHandle,InputDigitalActionHandle_t digitalActionHandle,EInputActionOrigin * originsOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940322"></a>

## SteamAPI_ISteamInput_GetStringForDigitalActionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 621 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetStringForDigitalActionName(ISteamInput * self,InputDigitalActionHandle_t eActionHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940323"></a>

## SteamAPI_ISteamInput_GetAnalogActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 622 · prototype

```
S_API InputAnalogActionHandle_t SteamAPI_ISteamInput_GetAnalogActionHandle(ISteamInput * self,const char * pszActionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940324"></a>

## SteamAPI_ISteamInput_GetAnalogActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 623 · prototype

```
S_API InputAnalogActionData_t SteamAPI_ISteamInput_GetAnalogActionData(ISteamInput * self,InputHandle_t inputHandle,InputAnalogActionHandle_t analogActionHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940325"></a>

## SteamAPI_ISteamInput_GetAnalogActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 624 · prototype

```
S_API int SteamAPI_ISteamInput_GetAnalogActionOrigins(ISteamInput * self,InputHandle_t inputHandle,InputActionSetHandle_t actionSetHandle,InputAnalogActionHandle_t analogActionHandle,EInputActionOrigin * originsOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940326"></a>

## SteamAPI_ISteamInput_GetGlyphPNGForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 625 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetGlyphPNGForActionOrigin(ISteamInput * self,EInputActionOrigin eOrigin,ESteamInputGlyphSize eSize,uint32 unFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940327"></a>

## SteamAPI_ISteamInput_GetGlyphSVGForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 626 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetGlyphSVGForActionOrigin(ISteamInput * self,EInputActionOrigin eOrigin,uint32 unFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940328"></a>

## SteamAPI_ISteamInput_GetGlyphForActionOrigin_Legacy

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 627 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetGlyphForActionOrigin_Legacy(ISteamInput * self,EInputActionOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940329"></a>

## SteamAPI_ISteamInput_GetStringForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 628 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetStringForActionOrigin(ISteamInput * self,EInputActionOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940330"></a>

## SteamAPI_ISteamInput_GetStringForAnalogActionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 629 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetStringForAnalogActionName(ISteamInput * self,InputAnalogActionHandle_t eActionHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940331"></a>

## SteamAPI_ISteamInput_StopAnalogActionMomentum

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 630 · prototype

```
S_API void SteamAPI_ISteamInput_StopAnalogActionMomentum(ISteamInput * self,InputHandle_t inputHandle,InputAnalogActionHandle_t eAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940332"></a>

## SteamAPI_ISteamInput_GetMotionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 631 · prototype

```
S_API InputMotionData_t SteamAPI_ISteamInput_GetMotionData(ISteamInput * self,InputHandle_t inputHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940333"></a>

## SteamAPI_ISteamInput_TriggerVibration

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 632 · prototype

```
S_API void SteamAPI_ISteamInput_TriggerVibration(ISteamInput * self,InputHandle_t inputHandle,unsigned short usLeftSpeed,unsigned short usRightSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940334"></a>

## SteamAPI_ISteamInput_TriggerVibrationExtended

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 633 · prototype

```
S_API void SteamAPI_ISteamInput_TriggerVibrationExtended(ISteamInput * self,InputHandle_t inputHandle,unsigned short usLeftSpeed,unsigned short usRightSpeed,unsigned short usLeftTriggerSpeed,unsigned short usRightTriggerSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940335"></a>

## SteamAPI_ISteamInput_TriggerSimpleHapticEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 634 · prototype

```
S_API void SteamAPI_ISteamInput_TriggerSimpleHapticEvent(ISteamInput * self,InputHandle_t inputHandle,EControllerHapticLocation eHapticLocation,uint8 nIntensity,char nGainDB,uint8 nOtherIntensity,char nOtherGainDB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940336"></a>

## SteamAPI_ISteamInput_SetLEDColor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 635 · prototype

```
S_API void SteamAPI_ISteamInput_SetLEDColor(ISteamInput * self,InputHandle_t inputHandle,uint8 nColorR,uint8 nColorG,uint8 nColorB,unsigned int nFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940337"></a>

## SteamAPI_ISteamInput_Legacy_TriggerHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 636 · prototype

```
S_API void SteamAPI_ISteamInput_Legacy_TriggerHapticPulse(ISteamInput * self,InputHandle_t inputHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940338"></a>

## SteamAPI_ISteamInput_Legacy_TriggerRepeatedHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 637 · prototype

```
S_API void SteamAPI_ISteamInput_Legacy_TriggerRepeatedHapticPulse(ISteamInput * self,InputHandle_t inputHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec,unsigned short usOffMicroSec,unsigned short unRepeat,unsigned int nFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940339"></a>

## SteamAPI_ISteamInput_ShowBindingPanel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 638 · prototype

```
S_API bool SteamAPI_ISteamInput_ShowBindingPanel(ISteamInput * self,InputHandle_t inputHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940340"></a>

## SteamAPI_ISteamInput_GetInputTypeForHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 639 · prototype

```
S_API ESteamInputType SteamAPI_ISteamInput_GetInputTypeForHandle(ISteamInput * self,InputHandle_t inputHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940341"></a>

## SteamAPI_ISteamInput_GetControllerForGamepadIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 640 · prototype

```
S_API InputHandle_t SteamAPI_ISteamInput_GetControllerForGamepadIndex(ISteamInput * self,int nIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940342"></a>

## SteamAPI_ISteamInput_GetGamepadIndexForController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 641 · prototype

```
S_API int SteamAPI_ISteamInput_GetGamepadIndexForController(ISteamInput * self,InputHandle_t ulinputHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940343"></a>

## SteamAPI_ISteamInput_GetStringForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 642 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetStringForXboxOrigin(ISteamInput * self,EXboxOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940344"></a>

## SteamAPI_ISteamInput_GetGlyphForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 643 · prototype

```
S_API const char * SteamAPI_ISteamInput_GetGlyphForXboxOrigin(ISteamInput * self,EXboxOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940345"></a>

## SteamAPI_ISteamInput_GetActionOriginFromXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 644 · prototype

```
S_API EInputActionOrigin SteamAPI_ISteamInput_GetActionOriginFromXboxOrigin(ISteamInput * self,InputHandle_t inputHandle,EXboxOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940346"></a>

## SteamAPI_ISteamInput_TranslateActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 645 · prototype

```
S_API EInputActionOrigin SteamAPI_ISteamInput_TranslateActionOrigin(ISteamInput * self,ESteamInputType eDestinationInputType,EInputActionOrigin eSourceOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940347"></a>

## SteamAPI_ISteamInput_GetDeviceBindingRevision

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 646 · prototype

```
S_API bool SteamAPI_ISteamInput_GetDeviceBindingRevision(ISteamInput * self,InputHandle_t inputHandle,int * pMajor,int * pMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940348"></a>

## SteamAPI_ISteamInput_GetRemotePlaySessionID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 647 · prototype

```
S_API uint32 SteamAPI_ISteamInput_GetRemotePlaySessionID(ISteamInput * self,InputHandle_t inputHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940349"></a>

## SteamAPI_ISteamInput_GetSessionInputConfigurationSettings

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 648 · prototype

```
S_API uint16 SteamAPI_ISteamInput_GetSessionInputConfigurationSettings(ISteamInput * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940350"></a>

## SteamAPI_ISteamInput_SetDualSenseTriggerEffect

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 649 · prototype

```
S_API void SteamAPI_ISteamInput_SetDualSenseTriggerEffect(ISteamInput * self,InputHandle_t inputHandle,const ScePadTriggerEffectParam * pParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940351"></a>

## SteamAPI_SteamController_v008

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 654 · prototype

```
S_API ISteamController * SteamAPI_SteamController_v008()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940352"></a>

## SteamAPI_SteamController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 656 · function

```
ISteamController * SteamAPI_SteamController()
```

Возвращает результат SteamAPI_SteamController_v008 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–656

```
656 Возвращает SteamAPI_SteamController_v008()
```

<a id="sym-1940353"></a>

## SteamAPI_ISteamController_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 657 · prototype

```
S_API bool SteamAPI_ISteamController_Init(ISteamController * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940354"></a>

## SteamAPI_ISteamController_Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 658 · prototype

```
S_API bool SteamAPI_ISteamController_Shutdown(ISteamController * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940355"></a>

## SteamAPI_ISteamController_RunFrame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 659 · prototype

```
S_API void SteamAPI_ISteamController_RunFrame(ISteamController * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940356"></a>

## SteamAPI_ISteamController_GetConnectedControllers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 660 · prototype

```
S_API int SteamAPI_ISteamController_GetConnectedControllers(ISteamController * self,ControllerHandle_t * handlesOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940357"></a>

## SteamAPI_ISteamController_GetActionSetHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 661 · prototype

```
S_API ControllerActionSetHandle_t SteamAPI_ISteamController_GetActionSetHandle(ISteamController * self,const char * pszActionSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940358"></a>

## SteamAPI_ISteamController_ActivateActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 662 · prototype

```
S_API void SteamAPI_ISteamController_ActivateActionSet(ISteamController * self,ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940359"></a>

## SteamAPI_ISteamController_GetCurrentActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 663 · prototype

```
S_API ControllerActionSetHandle_t SteamAPI_ISteamController_GetCurrentActionSet(ISteamController * self,ControllerHandle_t controllerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940360"></a>

## SteamAPI_ISteamController_ActivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 664 · prototype

```
S_API void SteamAPI_ISteamController_ActivateActionSetLayer(ISteamController * self,ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetLayerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940361"></a>

## SteamAPI_ISteamController_DeactivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 665 · prototype

```
S_API void SteamAPI_ISteamController_DeactivateActionSetLayer(ISteamController * self,ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetLayerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940362"></a>

## SteamAPI_ISteamController_DeactivateAllActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 666 · prototype

```
S_API void SteamAPI_ISteamController_DeactivateAllActionSetLayers(ISteamController * self,ControllerHandle_t controllerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940363"></a>

## SteamAPI_ISteamController_GetActiveActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 667 · prototype

```
S_API int SteamAPI_ISteamController_GetActiveActionSetLayers(ISteamController * self,ControllerHandle_t controllerHandle,ControllerActionSetHandle_t * handlesOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940364"></a>

## SteamAPI_ISteamController_GetDigitalActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 668 · prototype

```
S_API ControllerDigitalActionHandle_t SteamAPI_ISteamController_GetDigitalActionHandle(ISteamController * self,const char * pszActionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940365"></a>

## SteamAPI_ISteamController_GetDigitalActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 669 · prototype

```
S_API InputDigitalActionData_t SteamAPI_ISteamController_GetDigitalActionData(ISteamController * self,ControllerHandle_t controllerHandle,ControllerDigitalActionHandle_t digitalActionHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940366"></a>

## SteamAPI_ISteamController_GetDigitalActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 670 · prototype

```
S_API int SteamAPI_ISteamController_GetDigitalActionOrigins(ISteamController * self,ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetHandle,ControllerDigitalActionHandle_t digitalActionHandle,EControllerActionOrigin * originsOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940367"></a>

## SteamAPI_ISteamController_GetAnalogActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 671 · prototype

```
S_API ControllerAnalogActionHandle_t SteamAPI_ISteamController_GetAnalogActionHandle(ISteamController * self,const char * pszActionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940368"></a>

## SteamAPI_ISteamController_GetAnalogActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 672 · prototype

```
S_API InputAnalogActionData_t SteamAPI_ISteamController_GetAnalogActionData(ISteamController * self,ControllerHandle_t controllerHandle,ControllerAnalogActionHandle_t analogActionHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940369"></a>

## SteamAPI_ISteamController_GetAnalogActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 673 · prototype

```
S_API int SteamAPI_ISteamController_GetAnalogActionOrigins(ISteamController * self,ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetHandle,ControllerAnalogActionHandle_t analogActionHandle,EControllerActionOrigin * originsOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940370"></a>

## SteamAPI_ISteamController_GetGlyphForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 674 · prototype

```
S_API const char * SteamAPI_ISteamController_GetGlyphForActionOrigin(ISteamController * self,EControllerActionOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940371"></a>

## SteamAPI_ISteamController_GetStringForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 675 · prototype

```
S_API const char * SteamAPI_ISteamController_GetStringForActionOrigin(ISteamController * self,EControllerActionOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940372"></a>

## SteamAPI_ISteamController_StopAnalogActionMomentum

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 676 · prototype

```
S_API void SteamAPI_ISteamController_StopAnalogActionMomentum(ISteamController * self,ControllerHandle_t controllerHandle,ControllerAnalogActionHandle_t eAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940373"></a>

## SteamAPI_ISteamController_GetMotionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 677 · prototype

```
S_API InputMotionData_t SteamAPI_ISteamController_GetMotionData(ISteamController * self,ControllerHandle_t controllerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940374"></a>

## SteamAPI_ISteamController_TriggerHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 678 · prototype

```
S_API void SteamAPI_ISteamController_TriggerHapticPulse(ISteamController * self,ControllerHandle_t controllerHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940375"></a>

## SteamAPI_ISteamController_TriggerRepeatedHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 679 · prototype

```
S_API void SteamAPI_ISteamController_TriggerRepeatedHapticPulse(ISteamController * self,ControllerHandle_t controllerHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec,unsigned short usOffMicroSec,unsigned short unRepeat,unsigned int nFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940376"></a>

## SteamAPI_ISteamController_TriggerVibration

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 680 · prototype

```
S_API void SteamAPI_ISteamController_TriggerVibration(ISteamController * self,ControllerHandle_t controllerHandle,unsigned short usLeftSpeed,unsigned short usRightSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940377"></a>

## SteamAPI_ISteamController_SetLEDColor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 681 · prototype

```
S_API void SteamAPI_ISteamController_SetLEDColor(ISteamController * self,ControllerHandle_t controllerHandle,uint8 nColorR,uint8 nColorG,uint8 nColorB,unsigned int nFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940378"></a>

## SteamAPI_ISteamController_ShowBindingPanel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 682 · prototype

```
S_API bool SteamAPI_ISteamController_ShowBindingPanel(ISteamController * self,ControllerHandle_t controllerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940379"></a>

## SteamAPI_ISteamController_GetInputTypeForHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 683 · prototype

```
S_API ESteamInputType SteamAPI_ISteamController_GetInputTypeForHandle(ISteamController * self,ControllerHandle_t controllerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940380"></a>

## SteamAPI_ISteamController_GetControllerForGamepadIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 684 · prototype

```
S_API ControllerHandle_t SteamAPI_ISteamController_GetControllerForGamepadIndex(ISteamController * self,int nIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940381"></a>

## SteamAPI_ISteamController_GetGamepadIndexForController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 685 · prototype

```
S_API int SteamAPI_ISteamController_GetGamepadIndexForController(ISteamController * self,ControllerHandle_t ulControllerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940382"></a>

## SteamAPI_ISteamController_GetStringForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 686 · prototype

```
S_API const char * SteamAPI_ISteamController_GetStringForXboxOrigin(ISteamController * self,EXboxOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940383"></a>

## SteamAPI_ISteamController_GetGlyphForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 687 · prototype

```
S_API const char * SteamAPI_ISteamController_GetGlyphForXboxOrigin(ISteamController * self,EXboxOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940384"></a>

## SteamAPI_ISteamController_GetActionOriginFromXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 688 · prototype

```
S_API EControllerActionOrigin SteamAPI_ISteamController_GetActionOriginFromXboxOrigin(ISteamController * self,ControllerHandle_t controllerHandle,EXboxOrigin eOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940385"></a>

## SteamAPI_ISteamController_TranslateActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 689 · prototype

```
S_API EControllerActionOrigin SteamAPI_ISteamController_TranslateActionOrigin(ISteamController * self,ESteamInputType eDestinationInputType,EControllerActionOrigin eSourceOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940386"></a>

## SteamAPI_ISteamController_GetControllerBindingRevision

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 690 · prototype

```
S_API bool SteamAPI_ISteamController_GetControllerBindingRevision(ISteamController * self,ControllerHandle_t controllerHandle,int * pMajor,int * pMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940387"></a>

## SteamAPI_SteamUGC_v021

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 695 · prototype

```
S_API ISteamUGC * SteamAPI_SteamUGC_v021()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940388"></a>

## SteamAPI_SteamUGC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 697 · function

```
ISteamUGC * SteamAPI_SteamUGC()
```

Возвращает результат SteamAPI_SteamUGC_v021 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–697

```
697 Возвращает SteamAPI_SteamUGC_v021()
```

<a id="sym-1940389"></a>

## SteamAPI_SteamGameServerUGC_v021

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 700 · prototype

```
S_API ISteamUGC * SteamAPI_SteamGameServerUGC_v021()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940390"></a>

## SteamAPI_SteamGameServerUGC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 702 · function

```
ISteamUGC * SteamAPI_SteamGameServerUGC()
```

Возвращает результат SteamAPI_SteamGameServerUGC_v021 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–702

```
702 Возвращает SteamAPI_SteamGameServerUGC_v021()
```

<a id="sym-1940391"></a>

## SteamAPI_ISteamUGC_CreateQueryUserUGCRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 703 · prototype

```
S_API UGCQueryHandle_t SteamAPI_ISteamUGC_CreateQueryUserUGCRequest(ISteamUGC * self,AccountID_t unAccountID,EUserUGCList eListType,EUGCMatchingUGCType eMatchingUGCType,EUserUGCListSortOrder eSortOrder,AppId_t nCreatorAppID,AppId_t nConsumerAppID,uint32 unPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940392"></a>

## SteamAPI_ISteamUGC_CreateQueryAllUGCRequestPage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 704 · prototype

```
S_API UGCQueryHandle_t SteamAPI_ISteamUGC_CreateQueryAllUGCRequestPage(ISteamUGC * self,EUGCQuery eQueryType,EUGCMatchingUGCType eMatchingeMatchingUGCTypeFileType,AppId_t nCreatorAppID,AppId_t nConsumerAppID,uint32 unPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940393"></a>

## SteamAPI_ISteamUGC_CreateQueryAllUGCRequestCursor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 705 · prototype

```
S_API UGCQueryHandle_t SteamAPI_ISteamUGC_CreateQueryAllUGCRequestCursor(ISteamUGC * self,EUGCQuery eQueryType,EUGCMatchingUGCType eMatchingeMatchingUGCTypeFileType,AppId_t nCreatorAppID,AppId_t nConsumerAppID,const char * pchCursor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940394"></a>

## SteamAPI_ISteamUGC_CreateQueryUGCDetailsRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 706 · prototype

```
S_API UGCQueryHandle_t SteamAPI_ISteamUGC_CreateQueryUGCDetailsRequest(ISteamUGC * self,PublishedFileId_t * pvecPublishedFileID,uint32 unNumPublishedFileIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940395"></a>

## SteamAPI_ISteamUGC_SendQueryUGCRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 707 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_SendQueryUGCRequest(ISteamUGC * self,UGCQueryHandle_t handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940396"></a>

## SteamAPI_ISteamUGC_GetQueryUGCResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 708 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCResult(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,SteamUGCDetails_t * pDetails)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940397"></a>

## SteamAPI_ISteamUGC_GetQueryUGCNumTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 709 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetQueryUGCNumTags(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940398"></a>

## SteamAPI_ISteamUGC_GetQueryUGCTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 710 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCTag(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,uint32 indexTag,char * pchValue,uint32 cchValueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940399"></a>

## SteamAPI_ISteamUGC_GetQueryUGCTagDisplayName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 711 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCTagDisplayName(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,uint32 indexTag,char * pchValue,uint32 cchValueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940400"></a>

## SteamAPI_ISteamUGC_GetQueryUGCPreviewURL

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 712 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCPreviewURL(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,char * pchURL,uint32 cchURLSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940401"></a>

## SteamAPI_ISteamUGC_GetQueryUGCMetadata

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 713 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCMetadata(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,char * pchMetadata,uint32 cchMetadatasize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940402"></a>

## SteamAPI_ISteamUGC_GetQueryUGCChildren

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 714 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCChildren(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,PublishedFileId_t * pvecPublishedFileID,uint32 cMaxEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940403"></a>

## SteamAPI_ISteamUGC_GetQueryUGCStatistic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 715 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCStatistic(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,EItemStatistic eStatType,uint64 * pStatValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940404"></a>

## SteamAPI_ISteamUGC_GetQueryUGCNumAdditionalPreviews

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 716 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetQueryUGCNumAdditionalPreviews(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940405"></a>

## SteamAPI_ISteamUGC_GetQueryUGCAdditionalPreview

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 717 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCAdditionalPreview(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,uint32 previewIndex,char * pchURLOrVideoID,uint32 cchURLSize,char * pchOriginalFileName,uint32 cchOriginalFileNameSize,EItemPreviewType * pPreviewType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940406"></a>

## SteamAPI_ISteamUGC_GetQueryUGCNumKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 718 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetQueryUGCNumKeyValueTags(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940407"></a>

## SteamAPI_ISteamUGC_GetQueryUGCKeyValueTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 719 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryUGCKeyValueTag(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,uint32 keyValueTagIndex,char * pchKey,uint32 cchKeySize,char * pchValue,uint32 cchValueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940408"></a>

## SteamAPI_ISteamUGC_GetQueryFirstUGCKeyValueTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 720 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetQueryFirstUGCKeyValueTag(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,const char * pchKey,char * pchValue,uint32 cchValueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940409"></a>

## SteamAPI_ISteamUGC_GetNumSupportedGameVersions

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 721 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetNumSupportedGameVersions(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940410"></a>

## SteamAPI_ISteamUGC_GetSupportedGameVersionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 722 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetSupportedGameVersionData(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,uint32 versionIndex,char * pchGameBranchMin,char * pchGameBranchMax,uint32 cchGameBranchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940411"></a>

## SteamAPI_ISteamUGC_GetQueryUGCContentDescriptors

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 723 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetQueryUGCContentDescriptors(ISteamUGC * self,UGCQueryHandle_t handle,uint32 index,EUGCContentDescriptorID * pvecDescriptors,uint32 cMaxEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940412"></a>

## SteamAPI_ISteamUGC_ReleaseQueryUGCRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 724 · prototype

```
S_API bool SteamAPI_ISteamUGC_ReleaseQueryUGCRequest(ISteamUGC * self,UGCQueryHandle_t handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940413"></a>

## SteamAPI_ISteamUGC_AddRequiredTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 725 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddRequiredTag(ISteamUGC * self,UGCQueryHandle_t handle,const char * pTagName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940414"></a>

## SteamAPI_ISteamUGC_AddRequiredTagGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 726 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddRequiredTagGroup(ISteamUGC * self,UGCQueryHandle_t handle,const SteamParamStringArray_t * pTagGroups)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940415"></a>

## SteamAPI_ISteamUGC_AddExcludedTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 727 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddExcludedTag(ISteamUGC * self,UGCQueryHandle_t handle,const char * pTagName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940416"></a>

## SteamAPI_ISteamUGC_SetReturnOnlyIDs

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 728 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnOnlyIDs(ISteamUGC * self,UGCQueryHandle_t handle,bool bReturnOnlyIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940417"></a>

## SteamAPI_ISteamUGC_SetReturnKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 729 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnKeyValueTags(ISteamUGC * self,UGCQueryHandle_t handle,bool bReturnKeyValueTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940418"></a>

## SteamAPI_ISteamUGC_SetReturnLongDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 730 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnLongDescription(ISteamUGC * self,UGCQueryHandle_t handle,bool bReturnLongDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940419"></a>

## SteamAPI_ISteamUGC_SetReturnMetadata

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 731 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnMetadata(ISteamUGC * self,UGCQueryHandle_t handle,bool bReturnMetadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940420"></a>

## SteamAPI_ISteamUGC_SetReturnChildren

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 732 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnChildren(ISteamUGC * self,UGCQueryHandle_t handle,bool bReturnChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940421"></a>

## SteamAPI_ISteamUGC_SetReturnAdditionalPreviews

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 733 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnAdditionalPreviews(ISteamUGC * self,UGCQueryHandle_t handle,bool bReturnAdditionalPreviews)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940422"></a>

## SteamAPI_ISteamUGC_SetReturnTotalOnly

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 734 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnTotalOnly(ISteamUGC * self,UGCQueryHandle_t handle,bool bReturnTotalOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940423"></a>

## SteamAPI_ISteamUGC_SetReturnPlaytimeStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 735 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetReturnPlaytimeStats(ISteamUGC * self,UGCQueryHandle_t handle,uint32 unDays)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940424"></a>

## SteamAPI_ISteamUGC_SetLanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 736 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetLanguage(ISteamUGC * self,UGCQueryHandle_t handle,const char * pchLanguage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940425"></a>

## SteamAPI_ISteamUGC_SetAllowCachedResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 737 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetAllowCachedResponse(ISteamUGC * self,UGCQueryHandle_t handle,uint32 unMaxAgeSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940426"></a>

## SteamAPI_ISteamUGC_SetAdminQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 738 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetAdminQuery(ISteamUGC * self,UGCUpdateHandle_t handle,bool bAdminQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940427"></a>

## SteamAPI_ISteamUGC_SetCloudFileNameFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 739 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetCloudFileNameFilter(ISteamUGC * self,UGCQueryHandle_t handle,const char * pMatchCloudFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940428"></a>

## SteamAPI_ISteamUGC_SetMatchAnyTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 740 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetMatchAnyTag(ISteamUGC * self,UGCQueryHandle_t handle,bool bMatchAnyTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940429"></a>

## SteamAPI_ISteamUGC_SetSearchText

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 741 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetSearchText(ISteamUGC * self,UGCQueryHandle_t handle,const char * pSearchText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940430"></a>

## SteamAPI_ISteamUGC_SetRankedByTrendDays

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 742 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetRankedByTrendDays(ISteamUGC * self,UGCQueryHandle_t handle,uint32 unDays)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940431"></a>

## SteamAPI_ISteamUGC_SetTimeCreatedDateRange

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 743 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetTimeCreatedDateRange(ISteamUGC * self,UGCQueryHandle_t handle,RTime32 rtStart,RTime32 rtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940432"></a>

## SteamAPI_ISteamUGC_SetTimeUpdatedDateRange

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 744 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetTimeUpdatedDateRange(ISteamUGC * self,UGCQueryHandle_t handle,RTime32 rtStart,RTime32 rtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940433"></a>

## SteamAPI_ISteamUGC_AddRequiredKeyValueTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 745 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddRequiredKeyValueTag(ISteamUGC * self,UGCQueryHandle_t handle,const char * pKey,const char * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940434"></a>

## SteamAPI_ISteamUGC_RequestUGCDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 746 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_RequestUGCDetails(ISteamUGC * self,PublishedFileId_t nPublishedFileID,uint32 unMaxAgeSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940435"></a>

## SteamAPI_ISteamUGC_CreateItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 747 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_CreateItem(ISteamUGC * self,AppId_t nConsumerAppId,EWorkshopFileType eFileType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940436"></a>

## SteamAPI_ISteamUGC_StartItemUpdate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 748 · prototype

```
S_API UGCUpdateHandle_t SteamAPI_ISteamUGC_StartItemUpdate(ISteamUGC * self,AppId_t nConsumerAppId,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940437"></a>

## SteamAPI_ISteamUGC_SetItemTitle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 749 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemTitle(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pchTitle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940438"></a>

## SteamAPI_ISteamUGC_SetItemDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 750 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemDescription(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pchDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940439"></a>

## SteamAPI_ISteamUGC_SetItemUpdateLanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 751 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemUpdateLanguage(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pchLanguage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940440"></a>

## SteamAPI_ISteamUGC_SetItemMetadata

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 752 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemMetadata(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pchMetaData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940441"></a>

## SteamAPI_ISteamUGC_SetItemVisibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 753 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemVisibility(ISteamUGC * self,UGCUpdateHandle_t handle,ERemoteStoragePublishedFileVisibility eVisibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940442"></a>

## SteamAPI_ISteamUGC_SetItemTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 754 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemTags(ISteamUGC * self,UGCUpdateHandle_t updateHandle,const SteamParamStringArray_t * pTags,bool bAllowAdminTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940443"></a>

## SteamAPI_ISteamUGC_SetItemContent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 755 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemContent(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pszContentFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940444"></a>

## SteamAPI_ISteamUGC_SetItemPreview

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 756 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemPreview(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pszPreviewFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940445"></a>

## SteamAPI_ISteamUGC_SetAllowLegacyUpload

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 757 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetAllowLegacyUpload(ISteamUGC * self,UGCUpdateHandle_t handle,bool bAllowLegacyUpload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940446"></a>

## SteamAPI_ISteamUGC_RemoveAllItemKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 758 · prototype

```
S_API bool SteamAPI_ISteamUGC_RemoveAllItemKeyValueTags(ISteamUGC * self,UGCUpdateHandle_t handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940447"></a>

## SteamAPI_ISteamUGC_RemoveItemKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 759 · prototype

```
S_API bool SteamAPI_ISteamUGC_RemoveItemKeyValueTags(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pchKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940448"></a>

## SteamAPI_ISteamUGC_AddItemKeyValueTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 760 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddItemKeyValueTag(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pchKey,const char * pchValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940449"></a>

## SteamAPI_ISteamUGC_AddItemPreviewFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 761 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddItemPreviewFile(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pszPreviewFile,EItemPreviewType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940450"></a>

## SteamAPI_ISteamUGC_AddItemPreviewVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 762 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddItemPreviewVideo(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pszVideoID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940451"></a>

## SteamAPI_ISteamUGC_UpdateItemPreviewFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 763 · prototype

```
S_API bool SteamAPI_ISteamUGC_UpdateItemPreviewFile(ISteamUGC * self,UGCUpdateHandle_t handle,uint32 index,const char * pszPreviewFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940452"></a>

## SteamAPI_ISteamUGC_UpdateItemPreviewVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 764 · prototype

```
S_API bool SteamAPI_ISteamUGC_UpdateItemPreviewVideo(ISteamUGC * self,UGCUpdateHandle_t handle,uint32 index,const char * pszVideoID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940453"></a>

## SteamAPI_ISteamUGC_RemoveItemPreview

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 765 · prototype

```
S_API bool SteamAPI_ISteamUGC_RemoveItemPreview(ISteamUGC * self,UGCUpdateHandle_t handle,uint32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940454"></a>

## SteamAPI_ISteamUGC_AddContentDescriptor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 766 · prototype

```
S_API bool SteamAPI_ISteamUGC_AddContentDescriptor(ISteamUGC * self,UGCUpdateHandle_t handle,EUGCContentDescriptorID descid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940455"></a>

## SteamAPI_ISteamUGC_RemoveContentDescriptor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 767 · prototype

```
S_API bool SteamAPI_ISteamUGC_RemoveContentDescriptor(ISteamUGC * self,UGCUpdateHandle_t handle,EUGCContentDescriptorID descid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940456"></a>

## SteamAPI_ISteamUGC_SetRequiredGameVersions

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 768 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetRequiredGameVersions(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pszGameBranchMin,const char * pszGameBranchMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940457"></a>

## SteamAPI_ISteamUGC_SubmitItemUpdate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 769 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_SubmitItemUpdate(ISteamUGC * self,UGCUpdateHandle_t handle,const char * pchChangeNote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940458"></a>

## SteamAPI_ISteamUGC_GetItemUpdateProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 770 · prototype

```
S_API EItemUpdateStatus SteamAPI_ISteamUGC_GetItemUpdateProgress(ISteamUGC * self,UGCUpdateHandle_t handle,uint64 * punBytesProcessed,uint64 * punBytesTotal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940459"></a>

## SteamAPI_ISteamUGC_SetUserItemVote

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 771 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_SetUserItemVote(ISteamUGC * self,PublishedFileId_t nPublishedFileID,bool bVoteUp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940460"></a>

## SteamAPI_ISteamUGC_GetUserItemVote

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 772 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_GetUserItemVote(ISteamUGC * self,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940461"></a>

## SteamAPI_ISteamUGC_AddItemToFavorites

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 773 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_AddItemToFavorites(ISteamUGC * self,AppId_t nAppId,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940462"></a>

## SteamAPI_ISteamUGC_RemoveItemFromFavorites

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 774 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_RemoveItemFromFavorites(ISteamUGC * self,AppId_t nAppId,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940463"></a>

## SteamAPI_ISteamUGC_SubscribeItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 775 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_SubscribeItem(ISteamUGC * self,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940464"></a>

## SteamAPI_ISteamUGC_UnsubscribeItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 776 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_UnsubscribeItem(ISteamUGC * self,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940465"></a>

## SteamAPI_ISteamUGC_GetNumSubscribedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 777 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetNumSubscribedItems(ISteamUGC * self,bool bIncludeLocallyDisabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940466"></a>

## SteamAPI_ISteamUGC_GetSubscribedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 778 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetSubscribedItems(ISteamUGC * self,PublishedFileId_t * pvecPublishedFileID,uint32 cMaxEntries,bool bIncludeLocallyDisabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940467"></a>

## SteamAPI_ISteamUGC_GetItemState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 779 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetItemState(ISteamUGC * self,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940468"></a>

## SteamAPI_ISteamUGC_GetItemInstallInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 780 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetItemInstallInfo(ISteamUGC * self,PublishedFileId_t nPublishedFileID,uint64 * punSizeOnDisk,char * pchFolder,uint32 cchFolderSize,uint32 * punTimeStamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940469"></a>

## SteamAPI_ISteamUGC_GetItemDownloadInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 781 · prototype

```
S_API bool SteamAPI_ISteamUGC_GetItemDownloadInfo(ISteamUGC * self,PublishedFileId_t nPublishedFileID,uint64 * punBytesDownloaded,uint64 * punBytesTotal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940470"></a>

## SteamAPI_ISteamUGC_DownloadItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 782 · prototype

```
S_API bool SteamAPI_ISteamUGC_DownloadItem(ISteamUGC * self,PublishedFileId_t nPublishedFileID,bool bHighPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940471"></a>

## SteamAPI_ISteamUGC_BInitWorkshopForGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 783 · prototype

```
S_API bool SteamAPI_ISteamUGC_BInitWorkshopForGameServer(ISteamUGC * self,DepotId_t unWorkshopDepotID,const char * pszFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940472"></a>

## SteamAPI_ISteamUGC_SuspendDownloads

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 784 · prototype

```
S_API void SteamAPI_ISteamUGC_SuspendDownloads(ISteamUGC * self,bool bSuspend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940473"></a>

## SteamAPI_ISteamUGC_StartPlaytimeTracking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 785 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_StartPlaytimeTracking(ISteamUGC * self,PublishedFileId_t * pvecPublishedFileID,uint32 unNumPublishedFileIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940474"></a>

## SteamAPI_ISteamUGC_StopPlaytimeTracking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 786 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_StopPlaytimeTracking(ISteamUGC * self,PublishedFileId_t * pvecPublishedFileID,uint32 unNumPublishedFileIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940475"></a>

## SteamAPI_ISteamUGC_StopPlaytimeTrackingForAllItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 787 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_StopPlaytimeTrackingForAllItems(ISteamUGC * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940476"></a>

## SteamAPI_ISteamUGC_AddDependency

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 788 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_AddDependency(ISteamUGC * self,PublishedFileId_t nParentPublishedFileID,PublishedFileId_t nChildPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940477"></a>

## SteamAPI_ISteamUGC_RemoveDependency

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 789 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_RemoveDependency(ISteamUGC * self,PublishedFileId_t nParentPublishedFileID,PublishedFileId_t nChildPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940478"></a>

## SteamAPI_ISteamUGC_AddAppDependency

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 790 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_AddAppDependency(ISteamUGC * self,PublishedFileId_t nPublishedFileID,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940479"></a>

## SteamAPI_ISteamUGC_RemoveAppDependency

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 791 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_RemoveAppDependency(ISteamUGC * self,PublishedFileId_t nPublishedFileID,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940480"></a>

## SteamAPI_ISteamUGC_GetAppDependencies

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 792 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_GetAppDependencies(ISteamUGC * self,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940481"></a>

## SteamAPI_ISteamUGC_DeleteItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 793 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_DeleteItem(ISteamUGC * self,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940482"></a>

## SteamAPI_ISteamUGC_ShowWorkshopEULA

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 794 · prototype

```
S_API bool SteamAPI_ISteamUGC_ShowWorkshopEULA(ISteamUGC * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940483"></a>

## SteamAPI_ISteamUGC_GetWorkshopEULAStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 795 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUGC_GetWorkshopEULAStatus(ISteamUGC * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940484"></a>

## SteamAPI_ISteamUGC_GetUserContentDescriptorPreferences

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 796 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetUserContentDescriptorPreferences(ISteamUGC * self,EUGCContentDescriptorID * pvecDescriptors,uint32 cMaxEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940485"></a>

## SteamAPI_ISteamUGC_SetItemsDisabledLocally

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 797 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetItemsDisabledLocally(ISteamUGC * self,PublishedFileId_t * pvecPublishedFileIDs,uint32 unNumPublishedFileIDs,bool bDisabledLocally)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940486"></a>

## SteamAPI_ISteamUGC_SetSubscriptionsLoadOrder

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 798 · prototype

```
S_API bool SteamAPI_ISteamUGC_SetSubscriptionsLoadOrder(ISteamUGC * self,PublishedFileId_t * pvecPublishedFileIDs,uint32 unNumPublishedFileIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940487"></a>

## SteamAPI_ISteamUGC_MarkDownloadedItemAsUnused

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 799 · prototype

```
S_API bool SteamAPI_ISteamUGC_MarkDownloadedItemAsUnused(ISteamUGC * self,PublishedFileId_t nPublishedFileID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940488"></a>

## SteamAPI_ISteamUGC_GetNumDownloadedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 800 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetNumDownloadedItems(ISteamUGC * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940489"></a>

## SteamAPI_ISteamUGC_GetDownloadedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 801 · prototype

```
S_API uint32 SteamAPI_ISteamUGC_GetDownloadedItems(ISteamUGC * self,PublishedFileId_t * pvecPublishedFileIDs,uint32 cMaxEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940490"></a>

## SteamAPI_SteamHTMLSurface_v005

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 806 · prototype

```
S_API ISteamHTMLSurface * SteamAPI_SteamHTMLSurface_v005()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940491"></a>

## SteamAPI_SteamHTMLSurface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 808 · function

```
ISteamHTMLSurface * SteamAPI_SteamHTMLSurface()
```

Возвращает результат SteamAPI_SteamHTMLSurface_v005 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–808

```
808 Возвращает SteamAPI_SteamHTMLSurface_v005()
```

<a id="sym-1940492"></a>

## SteamAPI_ISteamHTMLSurface_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 809 · prototype

```
S_API bool SteamAPI_ISteamHTMLSurface_Init(ISteamHTMLSurface * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940493"></a>

## SteamAPI_ISteamHTMLSurface_Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 810 · prototype

```
S_API bool SteamAPI_ISteamHTMLSurface_Shutdown(ISteamHTMLSurface * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940494"></a>

## SteamAPI_ISteamHTMLSurface_CreateBrowser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 811 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamHTMLSurface_CreateBrowser(ISteamHTMLSurface * self,const char * pchUserAgent,const char * pchUserCSS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940495"></a>

## SteamAPI_ISteamHTMLSurface_RemoveBrowser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 812 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_RemoveBrowser(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940496"></a>

## SteamAPI_ISteamHTMLSurface_LoadURL

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 813 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_LoadURL(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,const char * pchURL,const char * pchPostData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940497"></a>

## SteamAPI_ISteamHTMLSurface_SetSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 814 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetSize(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,uint32 unWidth,uint32 unHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940498"></a>

## SteamAPI_ISteamHTMLSurface_StopLoad

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 815 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_StopLoad(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940499"></a>

## SteamAPI_ISteamHTMLSurface_Reload

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 816 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_Reload(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940500"></a>

## SteamAPI_ISteamHTMLSurface_GoBack

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 817 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_GoBack(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940501"></a>

## SteamAPI_ISteamHTMLSurface_GoForward

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 818 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_GoForward(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940502"></a>

## SteamAPI_ISteamHTMLSurface_AddHeader

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 819 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_AddHeader(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,const char * pchKey,const char * pchValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940503"></a>

## SteamAPI_ISteamHTMLSurface_ExecuteJavascript

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 820 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_ExecuteJavascript(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,const char * pchScript)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940504"></a>

## SteamAPI_ISteamHTMLSurface_MouseUp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 821 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_MouseUp(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,ISteamHTMLSurface::EHTMLMouseButton eMouseButton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940505"></a>

## SteamAPI_ISteamHTMLSurface_MouseDown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 822 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_MouseDown(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,ISteamHTMLSurface::EHTMLMouseButton eMouseButton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940506"></a>

## SteamAPI_ISteamHTMLSurface_MouseDoubleClick

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 823 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_MouseDoubleClick(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,ISteamHTMLSurface::EHTMLMouseButton eMouseButton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940507"></a>

## SteamAPI_ISteamHTMLSurface_MouseMove

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 824 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_MouseMove(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940508"></a>

## SteamAPI_ISteamHTMLSurface_MouseWheel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 825 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_MouseWheel(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,int32 nDelta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940509"></a>

## SteamAPI_ISteamHTMLSurface_KeyDown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 826 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_KeyDown(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,uint32 nNativeKeyCode,ISteamHTMLSurface::EHTMLKeyModifiers eHTMLKeyModifiers,bool bIsSystemKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940510"></a>

## SteamAPI_ISteamHTMLSurface_KeyUp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 827 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_KeyUp(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,uint32 nNativeKeyCode,ISteamHTMLSurface::EHTMLKeyModifiers eHTMLKeyModifiers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940511"></a>

## SteamAPI_ISteamHTMLSurface_KeyChar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 828 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_KeyChar(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,uint32 cUnicodeChar,ISteamHTMLSurface::EHTMLKeyModifiers eHTMLKeyModifiers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940512"></a>

## SteamAPI_ISteamHTMLSurface_SetHorizontalScroll

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 829 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetHorizontalScroll(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,uint32 nAbsolutePixelScroll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940513"></a>

## SteamAPI_ISteamHTMLSurface_SetVerticalScroll

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 830 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetVerticalScroll(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,uint32 nAbsolutePixelScroll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940514"></a>

## SteamAPI_ISteamHTMLSurface_SetKeyFocus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 831 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetKeyFocus(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,bool bHasKeyFocus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940515"></a>

## SteamAPI_ISteamHTMLSurface_ViewSource

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 832 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_ViewSource(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940516"></a>

## SteamAPI_ISteamHTMLSurface_CopyToClipboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 833 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_CopyToClipboard(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940517"></a>

## SteamAPI_ISteamHTMLSurface_PasteFromClipboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 834 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_PasteFromClipboard(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940518"></a>

## SteamAPI_ISteamHTMLSurface_Find

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 835 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_Find(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,const char * pchSearchStr,bool bCurrentlyInFind,bool bReverse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940519"></a>

## SteamAPI_ISteamHTMLSurface_StopFind

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 836 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_StopFind(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940520"></a>

## SteamAPI_ISteamHTMLSurface_GetLinkAtPosition

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 837 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_GetLinkAtPosition(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940521"></a>

## SteamAPI_ISteamHTMLSurface_SetCookie

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 838 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetCookie(ISteamHTMLSurface * self,const char * pchHostname,const char * pchKey,const char * pchValue,const char * pchPath,RTime32 nExpires,bool bSecure,bool bHTTPOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940522"></a>

## SteamAPI_ISteamHTMLSurface_SetPageScaleFactor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 839 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetPageScaleFactor(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,float flZoom,int nPointX,int nPointY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940523"></a>

## SteamAPI_ISteamHTMLSurface_SetBackgroundMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 840 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetBackgroundMode(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,bool bBackgroundMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940524"></a>

## SteamAPI_ISteamHTMLSurface_SetDPIScalingFactor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 841 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_SetDPIScalingFactor(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,float flDPIScaling)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940525"></a>

## SteamAPI_ISteamHTMLSurface_OpenDeveloperTools

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 842 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_OpenDeveloperTools(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940526"></a>

## SteamAPI_ISteamHTMLSurface_AllowStartRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 843 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_AllowStartRequest(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,bool bAllowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940527"></a>

## SteamAPI_ISteamHTMLSurface_JSDialogResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 844 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_JSDialogResponse(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,bool bResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940528"></a>

## SteamAPI_ISteamHTMLSurface_FileLoadDialogResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 845 · prototype

```
S_API void SteamAPI_ISteamHTMLSurface_FileLoadDialogResponse(ISteamHTMLSurface * self,HHTMLBrowser unBrowserHandle,const char ** pchSelectedFiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940529"></a>

## SteamAPI_SteamInventory_v003

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 850 · prototype

```
S_API ISteamInventory * SteamAPI_SteamInventory_v003()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940530"></a>

## SteamAPI_SteamInventory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 852 · function

```
ISteamInventory * SteamAPI_SteamInventory()
```

Возвращает результат SteamAPI_SteamInventory_v003 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–852

```
852 Возвращает SteamAPI_SteamInventory_v003()
```

<a id="sym-1940531"></a>

## SteamAPI_SteamGameServerInventory_v003

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 855 · prototype

```
S_API ISteamInventory * SteamAPI_SteamGameServerInventory_v003()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940532"></a>

## SteamAPI_SteamGameServerInventory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 857 · function

```
ISteamInventory * SteamAPI_SteamGameServerInventory()
```

Возвращает результат SteamAPI_SteamGameServerInventory_v003 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–857

```
857 Возвращает SteamAPI_SteamGameServerInventory_v003()
```

<a id="sym-1940533"></a>

## SteamAPI_ISteamInventory_GetResultStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 858 · prototype

```
S_API EResult SteamAPI_ISteamInventory_GetResultStatus(ISteamInventory * self,SteamInventoryResult_t resultHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940534"></a>

## SteamAPI_ISteamInventory_GetResultItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 859 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetResultItems(ISteamInventory * self,SteamInventoryResult_t resultHandle,SteamItemDetails_t * pOutItemsArray,uint32 * punOutItemsArraySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940535"></a>

## SteamAPI_ISteamInventory_GetResultItemProperty

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 860 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetResultItemProperty(ISteamInventory * self,SteamInventoryResult_t resultHandle,uint32 unItemIndex,const char * pchPropertyName,char * pchValueBuffer,uint32 * punValueBufferSizeOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940536"></a>

## SteamAPI_ISteamInventory_GetResultTimestamp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 861 · prototype

```
S_API uint32 SteamAPI_ISteamInventory_GetResultTimestamp(ISteamInventory * self,SteamInventoryResult_t resultHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940537"></a>

## SteamAPI_ISteamInventory_CheckResultSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 862 · prototype

```
S_API bool SteamAPI_ISteamInventory_CheckResultSteamID(ISteamInventory * self,SteamInventoryResult_t resultHandle,uint64_steamid steamIDExpected)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940538"></a>

## SteamAPI_ISteamInventory_DestroyResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 863 · prototype

```
S_API void SteamAPI_ISteamInventory_DestroyResult(ISteamInventory * self,SteamInventoryResult_t resultHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940539"></a>

## SteamAPI_ISteamInventory_GetAllItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 864 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetAllItems(ISteamInventory * self,SteamInventoryResult_t * pResultHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940540"></a>

## SteamAPI_ISteamInventory_GetItemsByID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 865 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetItemsByID(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,const SteamItemInstanceID_t * pInstanceIDs,uint32 unCountInstanceIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940541"></a>

## SteamAPI_ISteamInventory_SerializeResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 866 · prototype

```
S_API bool SteamAPI_ISteamInventory_SerializeResult(ISteamInventory * self,SteamInventoryResult_t resultHandle,void * pOutBuffer,uint32 * punOutBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940542"></a>

## SteamAPI_ISteamInventory_DeserializeResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 867 · prototype

```
S_API bool SteamAPI_ISteamInventory_DeserializeResult(ISteamInventory * self,SteamInventoryResult_t * pOutResultHandle,const void * pBuffer,uint32 unBufferSize,bool bRESERVED_MUST_BE_FALSE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940543"></a>

## SteamAPI_ISteamInventory_GenerateItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 868 · prototype

```
S_API bool SteamAPI_ISteamInventory_GenerateItems(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,const SteamItemDef_t * pArrayItemDefs,const uint32 * punArrayQuantity,uint32 unArrayLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940544"></a>

## SteamAPI_ISteamInventory_GrantPromoItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 869 · prototype

```
S_API bool SteamAPI_ISteamInventory_GrantPromoItems(ISteamInventory * self,SteamInventoryResult_t * pResultHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940545"></a>

## SteamAPI_ISteamInventory_AddPromoItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 870 · prototype

```
S_API bool SteamAPI_ISteamInventory_AddPromoItem(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,SteamItemDef_t itemDef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940546"></a>

## SteamAPI_ISteamInventory_AddPromoItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 871 · prototype

```
S_API bool SteamAPI_ISteamInventory_AddPromoItems(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,const SteamItemDef_t * pArrayItemDefs,uint32 unArrayLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940547"></a>

## SteamAPI_ISteamInventory_ConsumeItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 872 · prototype

```
S_API bool SteamAPI_ISteamInventory_ConsumeItem(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,SteamItemInstanceID_t itemConsume,uint32 unQuantity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940548"></a>

## SteamAPI_ISteamInventory_ExchangeItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 873 · prototype

```
S_API bool SteamAPI_ISteamInventory_ExchangeItems(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,const SteamItemDef_t * pArrayGenerate,const uint32 * punArrayGenerateQuantity,uint32 unArrayGenerateLength,const SteamItemInstanceID_t * pArrayDestroy,const uint32 * punArrayDestroyQuantity,uint32 unArrayDestroyLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940549"></a>

## SteamAPI_ISteamInventory_TransferItemQuantity

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 874 · prototype

```
S_API bool SteamAPI_ISteamInventory_TransferItemQuantity(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,SteamItemInstanceID_t itemIdSource,uint32 unQuantity,SteamItemInstanceID_t itemIdDest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940550"></a>

## SteamAPI_ISteamInventory_SendItemDropHeartbeat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 875 · prototype

```
S_API void SteamAPI_ISteamInventory_SendItemDropHeartbeat(ISteamInventory * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940551"></a>

## SteamAPI_ISteamInventory_TriggerItemDrop

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 876 · prototype

```
S_API bool SteamAPI_ISteamInventory_TriggerItemDrop(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,SteamItemDef_t dropListDefinition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940552"></a>

## SteamAPI_ISteamInventory_TradeItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 877 · prototype

```
S_API bool SteamAPI_ISteamInventory_TradeItems(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,uint64_steamid steamIDTradePartner,const SteamItemInstanceID_t * pArrayGive,const uint32 * pArrayGiveQuantity,uint32 nArrayGiveLength,const SteamItemInstanceID_t * pArrayGet,const uint32 * pArrayGetQuantity,uint32 nArrayGetLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940553"></a>

## SteamAPI_ISteamInventory_LoadItemDefinitions

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 878 · prototype

```
S_API bool SteamAPI_ISteamInventory_LoadItemDefinitions(ISteamInventory * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940554"></a>

## SteamAPI_ISteamInventory_GetItemDefinitionIDs

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 879 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetItemDefinitionIDs(ISteamInventory * self,SteamItemDef_t * pItemDefIDs,uint32 * punItemDefIDsArraySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940555"></a>

## SteamAPI_ISteamInventory_GetItemDefinitionProperty

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 880 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetItemDefinitionProperty(ISteamInventory * self,SteamItemDef_t iDefinition,const char * pchPropertyName,char * pchValueBuffer,uint32 * punValueBufferSizeOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940556"></a>

## SteamAPI_ISteamInventory_RequestEligiblePromoItemDefinitionsIDs

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 881 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamInventory_RequestEligiblePromoItemDefinitionsIDs(ISteamInventory * self,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940557"></a>

## SteamAPI_ISteamInventory_GetEligiblePromoItemDefinitionIDs

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 882 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetEligiblePromoItemDefinitionIDs(ISteamInventory * self,uint64_steamid steamID,SteamItemDef_t * pItemDefIDs,uint32 * punItemDefIDsArraySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940558"></a>

## SteamAPI_ISteamInventory_StartPurchase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 883 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamInventory_StartPurchase(ISteamInventory * self,const SteamItemDef_t * pArrayItemDefs,const uint32 * punArrayQuantity,uint32 unArrayLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940559"></a>

## SteamAPI_ISteamInventory_RequestPrices

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 884 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamInventory_RequestPrices(ISteamInventory * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940560"></a>

## SteamAPI_ISteamInventory_GetNumItemsWithPrices

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 885 · prototype

```
S_API uint32 SteamAPI_ISteamInventory_GetNumItemsWithPrices(ISteamInventory * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940561"></a>

## SteamAPI_ISteamInventory_GetItemsWithPrices

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 886 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetItemsWithPrices(ISteamInventory * self,SteamItemDef_t * pArrayItemDefs,uint64 * pCurrentPrices,uint64 * pBasePrices,uint32 unArrayLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940562"></a>

## SteamAPI_ISteamInventory_GetItemPrice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 887 · prototype

```
S_API bool SteamAPI_ISteamInventory_GetItemPrice(ISteamInventory * self,SteamItemDef_t iDefinition,uint64 * pCurrentPrice,uint64 * pBasePrice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940563"></a>

## SteamAPI_ISteamInventory_StartUpdateProperties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 888 · prototype

```
S_API SteamInventoryUpdateHandle_t SteamAPI_ISteamInventory_StartUpdateProperties(ISteamInventory * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940564"></a>

## SteamAPI_ISteamInventory_RemoveProperty

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 889 · prototype

```
S_API bool SteamAPI_ISteamInventory_RemoveProperty(ISteamInventory * self,SteamInventoryUpdateHandle_t handle,SteamItemInstanceID_t nItemID,const char * pchPropertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940565"></a>

## SteamAPI_ISteamInventory_SetPropertyString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 890 · prototype

```
S_API bool SteamAPI_ISteamInventory_SetPropertyString(ISteamInventory * self,SteamInventoryUpdateHandle_t handle,SteamItemInstanceID_t nItemID,const char * pchPropertyName,const char * pchPropertyValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940566"></a>

## SteamAPI_ISteamInventory_SetPropertyBool

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 891 · prototype

```
S_API bool SteamAPI_ISteamInventory_SetPropertyBool(ISteamInventory * self,SteamInventoryUpdateHandle_t handle,SteamItemInstanceID_t nItemID,const char * pchPropertyName,bool bValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940567"></a>

## SteamAPI_ISteamInventory_SetPropertyInt64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 892 · prototype

```
S_API bool SteamAPI_ISteamInventory_SetPropertyInt64(ISteamInventory * self,SteamInventoryUpdateHandle_t handle,SteamItemInstanceID_t nItemID,const char * pchPropertyName,int64 nValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940568"></a>

## SteamAPI_ISteamInventory_SetPropertyFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 893 · prototype

```
S_API bool SteamAPI_ISteamInventory_SetPropertyFloat(ISteamInventory * self,SteamInventoryUpdateHandle_t handle,SteamItemInstanceID_t nItemID,const char * pchPropertyName,float flValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940569"></a>

## SteamAPI_ISteamInventory_SubmitUpdateProperties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 894 · prototype

```
S_API bool SteamAPI_ISteamInventory_SubmitUpdateProperties(ISteamInventory * self,SteamInventoryUpdateHandle_t handle,SteamInventoryResult_t * pResultHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940570"></a>

## SteamAPI_ISteamInventory_InspectItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 895 · prototype

```
S_API bool SteamAPI_ISteamInventory_InspectItem(ISteamInventory * self,SteamInventoryResult_t * pResultHandle,const char * pchItemToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940571"></a>

## SteamAPI_SteamTimeline_v004

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 900 · prototype

```
S_API ISteamTimeline * SteamAPI_SteamTimeline_v004()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940572"></a>

## SteamAPI_SteamTimeline

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 902 · function

```
ISteamTimeline * SteamAPI_SteamTimeline()
```

Возвращает результат SteamAPI_SteamTimeline_v004 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–902

```
902 Возвращает SteamAPI_SteamTimeline_v004()
```

<a id="sym-1940573"></a>

## SteamAPI_ISteamTimeline_SetTimelineTooltip

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 903 · prototype

```
S_API void SteamAPI_ISteamTimeline_SetTimelineTooltip(ISteamTimeline * self,const char * pchDescription,float flTimeDelta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940574"></a>

## SteamAPI_ISteamTimeline_ClearTimelineTooltip

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 904 · prototype

```
S_API void SteamAPI_ISteamTimeline_ClearTimelineTooltip(ISteamTimeline * self,float flTimeDelta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940575"></a>

## SteamAPI_ISteamTimeline_SetTimelineGameMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 905 · prototype

```
S_API void SteamAPI_ISteamTimeline_SetTimelineGameMode(ISteamTimeline * self,ETimelineGameMode eMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940576"></a>

## SteamAPI_ISteamTimeline_AddInstantaneousTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 906 · prototype

```
S_API TimelineEventHandle_t SteamAPI_ISteamTimeline_AddInstantaneousTimelineEvent(ISteamTimeline * self,const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unIconPriority,float flStartOffsetSeconds,ETimelineEventClipPriority ePossibleClip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940577"></a>

## SteamAPI_ISteamTimeline_AddRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 907 · prototype

```
S_API TimelineEventHandle_t SteamAPI_ISteamTimeline_AddRangeTimelineEvent(ISteamTimeline * self,const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unIconPriority,float flStartOffsetSeconds,float flDuration,ETimelineEventClipPriority ePossibleClip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940578"></a>

## SteamAPI_ISteamTimeline_StartRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 908 · prototype

```
S_API TimelineEventHandle_t SteamAPI_ISteamTimeline_StartRangeTimelineEvent(ISteamTimeline * self,const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unPriority,float flStartOffsetSeconds,ETimelineEventClipPriority ePossibleClip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940579"></a>

## SteamAPI_ISteamTimeline_UpdateRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 909 · prototype

```
S_API void SteamAPI_ISteamTimeline_UpdateRangeTimelineEvent(ISteamTimeline * self,TimelineEventHandle_t ulEvent,const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unPriority,ETimelineEventClipPriority ePossibleClip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940580"></a>

## SteamAPI_ISteamTimeline_EndRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 910 · prototype

```
S_API void SteamAPI_ISteamTimeline_EndRangeTimelineEvent(ISteamTimeline * self,TimelineEventHandle_t ulEvent,float flEndOffsetSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940581"></a>

## SteamAPI_ISteamTimeline_RemoveTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 911 · prototype

```
S_API void SteamAPI_ISteamTimeline_RemoveTimelineEvent(ISteamTimeline * self,TimelineEventHandle_t ulEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940582"></a>

## SteamAPI_ISteamTimeline_DoesEventRecordingExist

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 912 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamTimeline_DoesEventRecordingExist(ISteamTimeline * self,TimelineEventHandle_t ulEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940583"></a>

## SteamAPI_ISteamTimeline_StartGamePhase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 913 · prototype

```
S_API void SteamAPI_ISteamTimeline_StartGamePhase(ISteamTimeline * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940584"></a>

## SteamAPI_ISteamTimeline_EndGamePhase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 914 · prototype

```
S_API void SteamAPI_ISteamTimeline_EndGamePhase(ISteamTimeline * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940585"></a>

## SteamAPI_ISteamTimeline_SetGamePhaseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 915 · prototype

```
S_API void SteamAPI_ISteamTimeline_SetGamePhaseID(ISteamTimeline * self,const char * pchPhaseID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940586"></a>

## SteamAPI_ISteamTimeline_DoesGamePhaseRecordingExist

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 916 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamTimeline_DoesGamePhaseRecordingExist(ISteamTimeline * self,const char * pchPhaseID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940587"></a>

## SteamAPI_ISteamTimeline_AddGamePhaseTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 917 · prototype

```
S_API void SteamAPI_ISteamTimeline_AddGamePhaseTag(ISteamTimeline * self,const char * pchTagName,const char * pchTagIcon,const char * pchTagGroup,uint32 unPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940588"></a>

## SteamAPI_ISteamTimeline_SetGamePhaseAttribute

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 918 · prototype

```
S_API void SteamAPI_ISteamTimeline_SetGamePhaseAttribute(ISteamTimeline * self,const char * pchAttributeGroup,const char * pchAttributeValue,uint32 unPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940589"></a>

## SteamAPI_ISteamTimeline_OpenOverlayToGamePhase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 919 · prototype

```
S_API void SteamAPI_ISteamTimeline_OpenOverlayToGamePhase(ISteamTimeline * self,const char * pchPhaseID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940590"></a>

## SteamAPI_ISteamTimeline_OpenOverlayToTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 920 · prototype

```
S_API void SteamAPI_ISteamTimeline_OpenOverlayToTimelineEvent(ISteamTimeline * self,const TimelineEventHandle_t ulEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940591"></a>

## SteamAPI_SteamVideo_v007

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 925 · prototype

```
S_API ISteamVideo * SteamAPI_SteamVideo_v007()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940592"></a>

## SteamAPI_SteamVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 927 · function

```
ISteamVideo * SteamAPI_SteamVideo()
```

Возвращает результат SteamAPI_SteamVideo_v007 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–927

```
927 Возвращает SteamAPI_SteamVideo_v007()
```

<a id="sym-1940593"></a>

## SteamAPI_ISteamVideo_GetVideoURL

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 928 · prototype

```
S_API void SteamAPI_ISteamVideo_GetVideoURL(ISteamVideo * self,AppId_t unVideoAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940594"></a>

## SteamAPI_ISteamVideo_IsBroadcasting

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 929 · prototype

```
S_API bool SteamAPI_ISteamVideo_IsBroadcasting(ISteamVideo * self,int * pnNumViewers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940595"></a>

## SteamAPI_ISteamVideo_GetOPFSettings

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 930 · prototype

```
S_API void SteamAPI_ISteamVideo_GetOPFSettings(ISteamVideo * self,AppId_t unVideoAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940596"></a>

## SteamAPI_ISteamVideo_GetOPFStringForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 931 · prototype

```
S_API bool SteamAPI_ISteamVideo_GetOPFStringForApp(ISteamVideo * self,AppId_t unVideoAppID,char * pchBuffer,int32 * pnBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940597"></a>

## SteamAPI_SteamParentalSettings_v001

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 936 · prototype

```
S_API ISteamParentalSettings * SteamAPI_SteamParentalSettings_v001()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940598"></a>

## SteamAPI_SteamParentalSettings

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 938 · function

```
ISteamParentalSettings * SteamAPI_SteamParentalSettings()
```

Возвращает результат SteamAPI_SteamParentalSettings_v001 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–938

```
938 Возвращает SteamAPI_SteamParentalSettings_v001()
```

<a id="sym-1940599"></a>

## SteamAPI_ISteamParentalSettings_BIsParentalLockEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 939 · prototype

```
S_API bool SteamAPI_ISteamParentalSettings_BIsParentalLockEnabled(ISteamParentalSettings * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940600"></a>

## SteamAPI_ISteamParentalSettings_BIsParentalLockLocked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 940 · prototype

```
S_API bool SteamAPI_ISteamParentalSettings_BIsParentalLockLocked(ISteamParentalSettings * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940601"></a>

## SteamAPI_ISteamParentalSettings_BIsAppBlocked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 941 · prototype

```
S_API bool SteamAPI_ISteamParentalSettings_BIsAppBlocked(ISteamParentalSettings * self,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940602"></a>

## SteamAPI_ISteamParentalSettings_BIsAppInBlockList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 942 · prototype

```
S_API bool SteamAPI_ISteamParentalSettings_BIsAppInBlockList(ISteamParentalSettings * self,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940603"></a>

## SteamAPI_ISteamParentalSettings_BIsFeatureBlocked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 943 · prototype

```
S_API bool SteamAPI_ISteamParentalSettings_BIsFeatureBlocked(ISteamParentalSettings * self,EParentalFeature eFeature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940604"></a>

## SteamAPI_ISteamParentalSettings_BIsFeatureInBlockList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 944 · prototype

```
S_API bool SteamAPI_ISteamParentalSettings_BIsFeatureInBlockList(ISteamParentalSettings * self,EParentalFeature eFeature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940605"></a>

## SteamAPI_SteamRemotePlay_v004

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 949 · prototype

```
S_API ISteamRemotePlay * SteamAPI_SteamRemotePlay_v004()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940606"></a>

## SteamAPI_SteamRemotePlay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 951 · function

```
ISteamRemotePlay * SteamAPI_SteamRemotePlay()
```

Возвращает результат SteamAPI_SteamRemotePlay_v004 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–951

```
951 Возвращает SteamAPI_SteamRemotePlay_v004()
```

<a id="sym-1940607"></a>

## SteamAPI_ISteamRemotePlay_GetSessionCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 952 · prototype

```
S_API uint32 SteamAPI_ISteamRemotePlay_GetSessionCount(ISteamRemotePlay * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940608"></a>

## SteamAPI_ISteamRemotePlay_GetSessionID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 953 · prototype

```
S_API RemotePlaySessionID_t SteamAPI_ISteamRemotePlay_GetSessionID(ISteamRemotePlay * self,int iSessionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940609"></a>

## SteamAPI_ISteamRemotePlay_BSessionRemotePlayTogether

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 954 · prototype

```
S_API bool SteamAPI_ISteamRemotePlay_BSessionRemotePlayTogether(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940610"></a>

## SteamAPI_ISteamRemotePlay_GetSessionSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 955 · prototype

```
S_API uint64_steamid SteamAPI_ISteamRemotePlay_GetSessionSteamID(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940611"></a>

## SteamAPI_ISteamRemotePlay_GetSessionGuestID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 956 · prototype

```
S_API uint32 SteamAPI_ISteamRemotePlay_GetSessionGuestID(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940612"></a>

## SteamAPI_ISteamRemotePlay_GetSmallSessionAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 957 · prototype

```
S_API int SteamAPI_ISteamRemotePlay_GetSmallSessionAvatar(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940613"></a>

## SteamAPI_ISteamRemotePlay_GetMediumSessionAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 958 · prototype

```
S_API int SteamAPI_ISteamRemotePlay_GetMediumSessionAvatar(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940614"></a>

## SteamAPI_ISteamRemotePlay_GetLargeSessionAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 959 · prototype

```
S_API int SteamAPI_ISteamRemotePlay_GetLargeSessionAvatar(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940615"></a>

## SteamAPI_ISteamRemotePlay_GetSessionClientName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 960 · prototype

```
S_API const char * SteamAPI_ISteamRemotePlay_GetSessionClientName(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940616"></a>

## SteamAPI_ISteamRemotePlay_GetSessionClientFormFactor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 961 · prototype

```
S_API ESteamDeviceFormFactor SteamAPI_ISteamRemotePlay_GetSessionClientFormFactor(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940617"></a>

## SteamAPI_ISteamRemotePlay_BGetSessionClientResolution

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 962 · prototype

```
S_API bool SteamAPI_ISteamRemotePlay_BGetSessionClientResolution(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID,int * pnResolutionX,int * pnResolutionY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940618"></a>

## SteamAPI_ISteamRemotePlay_ShowRemotePlayTogetherUI

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 963 · prototype

```
S_API bool SteamAPI_ISteamRemotePlay_ShowRemotePlayTogetherUI(ISteamRemotePlay * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940619"></a>

## SteamAPI_ISteamRemotePlay_BSendRemotePlayTogetherInvite

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 964 · prototype

```
S_API bool SteamAPI_ISteamRemotePlay_BSendRemotePlayTogetherInvite(ISteamRemotePlay * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940620"></a>

## SteamAPI_ISteamRemotePlay_BEnableRemotePlayTogetherDirectInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 965 · prototype

```
S_API bool SteamAPI_ISteamRemotePlay_BEnableRemotePlayTogetherDirectInput(ISteamRemotePlay * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940621"></a>

## SteamAPI_ISteamRemotePlay_DisableRemotePlayTogetherDirectInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 966 · prototype

```
S_API void SteamAPI_ISteamRemotePlay_DisableRemotePlayTogetherDirectInput(ISteamRemotePlay * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940622"></a>

## SteamAPI_ISteamRemotePlay_GetInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 967 · prototype

```
S_API uint32 SteamAPI_ISteamRemotePlay_GetInput(ISteamRemotePlay * self,RemotePlayInput_t * pInput,uint32 unMaxEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940623"></a>

## SteamAPI_ISteamRemotePlay_SetMouseVisibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 968 · prototype

```
S_API void SteamAPI_ISteamRemotePlay_SetMouseVisibility(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID,bool bVisible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940624"></a>

## SteamAPI_ISteamRemotePlay_SetMousePosition

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 969 · prototype

```
S_API void SteamAPI_ISteamRemotePlay_SetMousePosition(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID,float flNormalizedX,float flNormalizedY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940625"></a>

## SteamAPI_ISteamRemotePlay_CreateMouseCursor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 970 · prototype

```
S_API RemotePlayCursorID_t SteamAPI_ISteamRemotePlay_CreateMouseCursor(ISteamRemotePlay * self,int nWidth,int nHeight,int nHotX,int nHotY,const void * pBGRA,int nPitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940626"></a>

## SteamAPI_ISteamRemotePlay_SetMouseCursor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 971 · prototype

```
S_API void SteamAPI_ISteamRemotePlay_SetMouseCursor(ISteamRemotePlay * self,RemotePlaySessionID_t unSessionID,RemotePlayCursorID_t unCursorID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940627"></a>

## SteamAPI_SteamNetworkingMessages_SteamAPI_v002

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 976 · prototype

```
S_API ISteamNetworkingMessages * SteamAPI_SteamNetworkingMessages_SteamAPI_v002()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940628"></a>

## SteamAPI_SteamNetworkingMessages_SteamAPI

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 978 · function

```
ISteamNetworkingMessages * SteamAPI_SteamNetworkingMessages_SteamAPI()
```

Возвращает результат SteamAPI_SteamNetworkingMessages_SteamAPI_v002 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–978

```
978 Возвращает SteamAPI_SteamNetworkingMessages_SteamAPI_v002()
```

<a id="sym-1940629"></a>

## SteamAPI_SteamGameServerNetworkingMessages_SteamAPI_v002

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 981 · prototype

```
S_API ISteamNetworkingMessages * SteamAPI_SteamGameServerNetworkingMessages_SteamAPI_v002()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940630"></a>

## SteamAPI_SteamGameServerNetworkingMessages_SteamAPI

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 983 · function

```
ISteamNetworkingMessages * SteamAPI_SteamGameServerNetworkingMessages_SteamAPI()
```

Возвращает результат SteamAPI_SteamGameServerNetworkingMessages_SteamAPI_v002 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–983

```
983 Возвращает SteamAPI_SteamGameServerNetworkingMessages_SteamAPI_v002()
```

<a id="sym-1940631"></a>

## SteamAPI_ISteamNetworkingMessages_SendMessageToUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 984 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingMessages_SendMessageToUser(ISteamNetworkingMessages * self,const SteamNetworkingIdentity & identityRemote,const void * pubData,uint32 cubData,int nSendFlags,int nRemoteChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940632"></a>

## SteamAPI_ISteamNetworkingMessages_ReceiveMessagesOnChannel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 985 · prototype

```
S_API int SteamAPI_ISteamNetworkingMessages_ReceiveMessagesOnChannel(ISteamNetworkingMessages * self,int nLocalChannel,SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940633"></a>

## SteamAPI_ISteamNetworkingMessages_AcceptSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 986 · prototype

```
S_API bool SteamAPI_ISteamNetworkingMessages_AcceptSessionWithUser(ISteamNetworkingMessages * self,const SteamNetworkingIdentity & identityRemote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940634"></a>

## SteamAPI_ISteamNetworkingMessages_CloseSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 987 · prototype

```
S_API bool SteamAPI_ISteamNetworkingMessages_CloseSessionWithUser(ISteamNetworkingMessages * self,const SteamNetworkingIdentity & identityRemote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940635"></a>

## SteamAPI_ISteamNetworkingMessages_CloseChannelWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 988 · prototype

```
S_API bool SteamAPI_ISteamNetworkingMessages_CloseChannelWithUser(ISteamNetworkingMessages * self,const SteamNetworkingIdentity & identityRemote,int nLocalChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940636"></a>

## SteamAPI_ISteamNetworkingMessages_GetSessionConnectionInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 989 · prototype

```
S_API ESteamNetworkingConnectionState SteamAPI_ISteamNetworkingMessages_GetSessionConnectionInfo(ISteamNetworkingMessages * self,const SteamNetworkingIdentity & identityRemote,SteamNetConnectionInfo_t * pConnectionInfo,SteamNetConnectionRealTimeStatus_t * pQuickStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940637"></a>

## SteamAPI_SteamNetworkingSockets_SteamAPI_v012

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 994 · prototype

```
S_API ISteamNetworkingSockets * SteamAPI_SteamNetworkingSockets_SteamAPI_v012()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940638"></a>

## SteamAPI_SteamNetworkingSockets_SteamAPI

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 996 · function

```
ISteamNetworkingSockets * SteamAPI_SteamNetworkingSockets_SteamAPI()
```

Возвращает результат SteamAPI_SteamNetworkingSockets_SteamAPI_v012 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 996–996

```
996 Возвращает SteamAPI_SteamNetworkingSockets_SteamAPI_v012()
```

<a id="sym-1940639"></a>

## SteamAPI_SteamGameServerNetworkingSockets_SteamAPI_v012

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 999 · prototype

```
S_API ISteamNetworkingSockets * SteamAPI_SteamGameServerNetworkingSockets_SteamAPI_v012()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940640"></a>

## SteamAPI_SteamGameServerNetworkingSockets_SteamAPI

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1001 · function

```
ISteamNetworkingSockets * SteamAPI_SteamGameServerNetworkingSockets_SteamAPI()
```

Возвращает результат SteamAPI_SteamGameServerNetworkingSockets_SteamAPI_v012 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1001–1001

```
1001 Возвращает SteamAPI_SteamGameServerNetworkingSockets_SteamAPI_v012()
```

<a id="sym-1940641"></a>

## SteamAPI_ISteamNetworkingSockets_CreateListenSocketIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1002 · prototype

```
S_API HSteamListenSocket SteamAPI_ISteamNetworkingSockets_CreateListenSocketIP(ISteamNetworkingSockets * self,const SteamNetworkingIPAddr & localAddress,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940642"></a>

## SteamAPI_ISteamNetworkingSockets_ConnectByIPAddress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1003 · prototype

```
S_API HSteamNetConnection SteamAPI_ISteamNetworkingSockets_ConnectByIPAddress(ISteamNetworkingSockets * self,const SteamNetworkingIPAddr & address,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940643"></a>

## SteamAPI_ISteamNetworkingSockets_CreateListenSocketP2P

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1004 · prototype

```
S_API HSteamListenSocket SteamAPI_ISteamNetworkingSockets_CreateListenSocketP2P(ISteamNetworkingSockets * self,int nLocalVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940644"></a>

## SteamAPI_ISteamNetworkingSockets_ConnectP2P

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1005 · prototype

```
S_API HSteamNetConnection SteamAPI_ISteamNetworkingSockets_ConnectP2P(ISteamNetworkingSockets * self,const SteamNetworkingIdentity & identityRemote,int nRemoteVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940645"></a>

## SteamAPI_ISteamNetworkingSockets_AcceptConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1006 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_AcceptConnection(ISteamNetworkingSockets * self,HSteamNetConnection hConn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940646"></a>

## SteamAPI_ISteamNetworkingSockets_CloseConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1007 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_CloseConnection(ISteamNetworkingSockets * self,HSteamNetConnection hPeer,int nReason,const char * pszDebug,bool bEnableLinger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940647"></a>

## SteamAPI_ISteamNetworkingSockets_CloseListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1008 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_CloseListenSocket(ISteamNetworkingSockets * self,HSteamListenSocket hSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940648"></a>

## SteamAPI_ISteamNetworkingSockets_SetConnectionUserData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1009 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_SetConnectionUserData(ISteamNetworkingSockets * self,HSteamNetConnection hPeer,int64 nUserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940649"></a>

## SteamAPI_ISteamNetworkingSockets_GetConnectionUserData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1010 · prototype

```
S_API int64 SteamAPI_ISteamNetworkingSockets_GetConnectionUserData(ISteamNetworkingSockets * self,HSteamNetConnection hPeer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940650"></a>

## SteamAPI_ISteamNetworkingSockets_SetConnectionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1011 · prototype

```
S_API void SteamAPI_ISteamNetworkingSockets_SetConnectionName(ISteamNetworkingSockets * self,HSteamNetConnection hPeer,const char * pszName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940651"></a>

## SteamAPI_ISteamNetworkingSockets_GetConnectionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1012 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_GetConnectionName(ISteamNetworkingSockets * self,HSteamNetConnection hPeer,char * pszName,int nMaxLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940652"></a>

## SteamAPI_ISteamNetworkingSockets_SendMessageToConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1013 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_SendMessageToConnection(ISteamNetworkingSockets * self,HSteamNetConnection hConn,const void * pData,uint32 cbData,int nSendFlags,int64 * pOutMessageNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940653"></a>

## SteamAPI_ISteamNetworkingSockets_SendMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1014 · prototype

```
S_API void SteamAPI_ISteamNetworkingSockets_SendMessages(ISteamNetworkingSockets * self,int nMessages,SteamNetworkingMessage_t * const * pMessages,int64 * pOutMessageNumberOrResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940654"></a>

## SteamAPI_ISteamNetworkingSockets_FlushMessagesOnConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1015 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_FlushMessagesOnConnection(ISteamNetworkingSockets * self,HSteamNetConnection hConn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940655"></a>

## SteamAPI_ISteamNetworkingSockets_ReceiveMessagesOnConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1016 · prototype

```
S_API int SteamAPI_ISteamNetworkingSockets_ReceiveMessagesOnConnection(ISteamNetworkingSockets * self,HSteamNetConnection hConn,SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940656"></a>

## SteamAPI_ISteamNetworkingSockets_GetConnectionInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1017 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_GetConnectionInfo(ISteamNetworkingSockets * self,HSteamNetConnection hConn,SteamNetConnectionInfo_t * pInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940657"></a>

## SteamAPI_ISteamNetworkingSockets_GetConnectionRealTimeStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1018 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_GetConnectionRealTimeStatus(ISteamNetworkingSockets * self,HSteamNetConnection hConn,SteamNetConnectionRealTimeStatus_t * pStatus,int nLanes,SteamNetConnectionRealTimeLaneStatus_t * pLanes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940658"></a>

## SteamAPI_ISteamNetworkingSockets_GetDetailedConnectionStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1019 · prototype

```
S_API int SteamAPI_ISteamNetworkingSockets_GetDetailedConnectionStatus(ISteamNetworkingSockets * self,HSteamNetConnection hConn,char * pszBuf,int cbBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940659"></a>

## SteamAPI_ISteamNetworkingSockets_GetListenSocketAddress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1020 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_GetListenSocketAddress(ISteamNetworkingSockets * self,HSteamListenSocket hSocket,SteamNetworkingIPAddr * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940660"></a>

## SteamAPI_ISteamNetworkingSockets_CreateSocketPair

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1021 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_CreateSocketPair(ISteamNetworkingSockets * self,HSteamNetConnection * pOutConnection1,HSteamNetConnection * pOutConnection2,bool bUseNetworkLoopback,const SteamNetworkingIdentity * pIdentity1,const SteamNetworkingIdentity * pIdentity2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940661"></a>

## SteamAPI_ISteamNetworkingSockets_ConfigureConnectionLanes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1022 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_ConfigureConnectionLanes(ISteamNetworkingSockets * self,HSteamNetConnection hConn,int nNumLanes,const int * pLanePriorities,const uint16 * pLaneWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940662"></a>

## SteamAPI_ISteamNetworkingSockets_GetIdentity

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1023 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_GetIdentity(ISteamNetworkingSockets * self,SteamNetworkingIdentity * pIdentity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940663"></a>

## SteamAPI_ISteamNetworkingSockets_InitAuthentication

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1024 · prototype

```
S_API ESteamNetworkingAvailability SteamAPI_ISteamNetworkingSockets_InitAuthentication(ISteamNetworkingSockets * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940664"></a>

## SteamAPI_ISteamNetworkingSockets_GetAuthenticationStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1025 · prototype

```
S_API ESteamNetworkingAvailability SteamAPI_ISteamNetworkingSockets_GetAuthenticationStatus(ISteamNetworkingSockets * self,SteamNetAuthenticationStatus_t * pDetails)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940665"></a>

## SteamAPI_ISteamNetworkingSockets_CreatePollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1026 · prototype

```
S_API HSteamNetPollGroup SteamAPI_ISteamNetworkingSockets_CreatePollGroup(ISteamNetworkingSockets * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940666"></a>

## SteamAPI_ISteamNetworkingSockets_DestroyPollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1027 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_DestroyPollGroup(ISteamNetworkingSockets * self,HSteamNetPollGroup hPollGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940667"></a>

## SteamAPI_ISteamNetworkingSockets_SetConnectionPollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1028 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_SetConnectionPollGroup(ISteamNetworkingSockets * self,HSteamNetConnection hConn,HSteamNetPollGroup hPollGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940668"></a>

## SteamAPI_ISteamNetworkingSockets_ReceiveMessagesOnPollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1029 · prototype

```
S_API int SteamAPI_ISteamNetworkingSockets_ReceiveMessagesOnPollGroup(ISteamNetworkingSockets * self,HSteamNetPollGroup hPollGroup,SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940669"></a>

## SteamAPI_ISteamNetworkingSockets_ReceivedRelayAuthTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1030 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_ReceivedRelayAuthTicket(ISteamNetworkingSockets * self,const void * pvTicket,int cbTicket,SteamDatagramRelayAuthTicket * pOutParsedTicket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940670"></a>

## SteamAPI_ISteamNetworkingSockets_FindRelayAuthTicketForServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1031 · prototype

```
S_API int SteamAPI_ISteamNetworkingSockets_FindRelayAuthTicketForServer(ISteamNetworkingSockets * self,const SteamNetworkingIdentity & identityGameServer,int nRemoteVirtualPort,SteamDatagramRelayAuthTicket * pOutParsedTicket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940671"></a>

## SteamAPI_ISteamNetworkingSockets_ConnectToHostedDedicatedServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1032 · prototype

```
S_API HSteamNetConnection SteamAPI_ISteamNetworkingSockets_ConnectToHostedDedicatedServer(ISteamNetworkingSockets * self,const SteamNetworkingIdentity & identityTarget,int nRemoteVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940672"></a>

## SteamAPI_ISteamNetworkingSockets_GetHostedDedicatedServerPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1033 · prototype

```
S_API uint16 SteamAPI_ISteamNetworkingSockets_GetHostedDedicatedServerPort(ISteamNetworkingSockets * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940673"></a>

## SteamAPI_ISteamNetworkingSockets_GetHostedDedicatedServerPOPID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1034 · prototype

```
S_API SteamNetworkingPOPID SteamAPI_ISteamNetworkingSockets_GetHostedDedicatedServerPOPID(ISteamNetworkingSockets * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940674"></a>

## SteamAPI_ISteamNetworkingSockets_GetHostedDedicatedServerAddress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1035 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_GetHostedDedicatedServerAddress(ISteamNetworkingSockets * self,SteamDatagramHostedAddress * pRouting)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940675"></a>

## SteamAPI_ISteamNetworkingSockets_CreateHostedDedicatedServerListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1036 · prototype

```
S_API HSteamListenSocket SteamAPI_ISteamNetworkingSockets_CreateHostedDedicatedServerListenSocket(ISteamNetworkingSockets * self,int nLocalVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940676"></a>

## SteamAPI_ISteamNetworkingSockets_GetGameCoordinatorServerLogin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1037 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_GetGameCoordinatorServerLogin(ISteamNetworkingSockets * self,SteamDatagramGameCoordinatorServerLogin * pLoginInfo,int * pcbSignedBlob,void * pBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940677"></a>

## SteamAPI_ISteamNetworkingSockets_ConnectP2PCustomSignaling

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1038 · prototype

```
S_API HSteamNetConnection SteamAPI_ISteamNetworkingSockets_ConnectP2PCustomSignaling(ISteamNetworkingSockets * self,ISteamNetworkingConnectionSignaling * pSignaling,const SteamNetworkingIdentity * pPeerIdentity,int nRemoteVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940678"></a>

## SteamAPI_ISteamNetworkingSockets_ReceivedP2PCustomSignal

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1039 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_ReceivedP2PCustomSignal(ISteamNetworkingSockets * self,const void * pMsg,int cbMsg,ISteamNetworkingSignalingRecvContext * pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940679"></a>

## SteamAPI_ISteamNetworkingSockets_GetCertificateRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1040 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_GetCertificateRequest(ISteamNetworkingSockets * self,int * pcbBlob,void * pBlob,SteamNetworkingErrMsg & errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940680"></a>

## SteamAPI_ISteamNetworkingSockets_SetCertificate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1041 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_SetCertificate(ISteamNetworkingSockets * self,const void * pCertificate,int cbCertificate,SteamNetworkingErrMsg & errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940681"></a>

## SteamAPI_ISteamNetworkingSockets_ResetIdentity

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1042 · prototype

```
S_API void SteamAPI_ISteamNetworkingSockets_ResetIdentity(ISteamNetworkingSockets * self,const SteamNetworkingIdentity * pIdentity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940682"></a>

## SteamAPI_ISteamNetworkingSockets_RunCallbacks

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1043 · prototype

```
S_API void SteamAPI_ISteamNetworkingSockets_RunCallbacks(ISteamNetworkingSockets * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940683"></a>

## SteamAPI_ISteamNetworkingSockets_BeginAsyncRequestFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1044 · prototype

```
S_API bool SteamAPI_ISteamNetworkingSockets_BeginAsyncRequestFakeIP(ISteamNetworkingSockets * self,int nNumPorts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940684"></a>

## SteamAPI_ISteamNetworkingSockets_GetFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1045 · prototype

```
S_API void SteamAPI_ISteamNetworkingSockets_GetFakeIP(ISteamNetworkingSockets * self,int idxFirstPort,SteamNetworkingFakeIPResult_t * pInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940685"></a>

## SteamAPI_ISteamNetworkingSockets_CreateListenSocketP2PFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1046 · prototype

```
S_API HSteamListenSocket SteamAPI_ISteamNetworkingSockets_CreateListenSocketP2PFakeIP(ISteamNetworkingSockets * self,int idxFakePort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940686"></a>

## SteamAPI_ISteamNetworkingSockets_GetRemoteFakeIPForConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1047 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingSockets_GetRemoteFakeIPForConnection(ISteamNetworkingSockets * self,HSteamNetConnection hConn,SteamNetworkingIPAddr * pOutAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940687"></a>

## SteamAPI_ISteamNetworkingSockets_CreateFakeUDPPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1048 · prototype

```
S_API ISteamNetworkingFakeUDPPort * SteamAPI_ISteamNetworkingSockets_CreateFakeUDPPort(ISteamNetworkingSockets * self,int idxFakeServerPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940688"></a>

## SteamAPI_SteamNetworkingUtils_SteamAPI_v004

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1053 · prototype

```
S_API ISteamNetworkingUtils * SteamAPI_SteamNetworkingUtils_SteamAPI_v004()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940689"></a>

## SteamAPI_SteamNetworkingUtils_SteamAPI

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1055 · function

```
ISteamNetworkingUtils * SteamAPI_SteamNetworkingUtils_SteamAPI()
```

Возвращает результат SteamAPI_SteamNetworkingUtils_SteamAPI_v004 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1055

```
1055 Возвращает SteamAPI_SteamNetworkingUtils_SteamAPI_v004()
```

<a id="sym-1940690"></a>

## SteamAPI_ISteamNetworkingUtils_AllocateMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1056 · prototype

```
S_API SteamNetworkingMessage_t * SteamAPI_ISteamNetworkingUtils_AllocateMessage(ISteamNetworkingUtils * self,int cbAllocateBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940691"></a>

## SteamAPI_ISteamNetworkingUtils_InitRelayNetworkAccess

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1057 · prototype

```
S_API void SteamAPI_ISteamNetworkingUtils_InitRelayNetworkAccess(ISteamNetworkingUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940692"></a>

## SteamAPI_ISteamNetworkingUtils_GetRelayNetworkStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1058 · prototype

```
S_API ESteamNetworkingAvailability SteamAPI_ISteamNetworkingUtils_GetRelayNetworkStatus(ISteamNetworkingUtils * self,SteamRelayNetworkStatus_t * pDetails)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940693"></a>

## SteamAPI_ISteamNetworkingUtils_GetLocalPingLocation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1059 · prototype

```
S_API float SteamAPI_ISteamNetworkingUtils_GetLocalPingLocation(ISteamNetworkingUtils * self,SteamNetworkPingLocation_t & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940694"></a>

## SteamAPI_ISteamNetworkingUtils_EstimatePingTimeBetweenTwoLocations

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1060 · prototype

```
S_API int SteamAPI_ISteamNetworkingUtils_EstimatePingTimeBetweenTwoLocations(ISteamNetworkingUtils * self,const SteamNetworkPingLocation_t & location1,const SteamNetworkPingLocation_t & location2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940695"></a>

## SteamAPI_ISteamNetworkingUtils_EstimatePingTimeFromLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1061 · prototype

```
S_API int SteamAPI_ISteamNetworkingUtils_EstimatePingTimeFromLocalHost(ISteamNetworkingUtils * self,const SteamNetworkPingLocation_t & remoteLocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940696"></a>

## SteamAPI_ISteamNetworkingUtils_ConvertPingLocationToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1062 · prototype

```
S_API void SteamAPI_ISteamNetworkingUtils_ConvertPingLocationToString(ISteamNetworkingUtils * self,const SteamNetworkPingLocation_t & location,char * pszBuf,int cchBufSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940697"></a>

## SteamAPI_ISteamNetworkingUtils_ParsePingLocationString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1063 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_ParsePingLocationString(ISteamNetworkingUtils * self,const char * pszString,SteamNetworkPingLocation_t & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940698"></a>

## SteamAPI_ISteamNetworkingUtils_CheckPingDataUpToDate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1064 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_CheckPingDataUpToDate(ISteamNetworkingUtils * self,float flMaxAgeSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940699"></a>

## SteamAPI_ISteamNetworkingUtils_GetPingToDataCenter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1065 · prototype

```
S_API int SteamAPI_ISteamNetworkingUtils_GetPingToDataCenter(ISteamNetworkingUtils * self,SteamNetworkingPOPID popID,SteamNetworkingPOPID * pViaRelayPoP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940700"></a>

## SteamAPI_ISteamNetworkingUtils_GetDirectPingToPOP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1066 · prototype

```
S_API int SteamAPI_ISteamNetworkingUtils_GetDirectPingToPOP(ISteamNetworkingUtils * self,SteamNetworkingPOPID popID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940701"></a>

## SteamAPI_ISteamNetworkingUtils_GetPOPCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1067 · prototype

```
S_API int SteamAPI_ISteamNetworkingUtils_GetPOPCount(ISteamNetworkingUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940702"></a>

## SteamAPI_ISteamNetworkingUtils_GetPOPList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1068 · prototype

```
S_API int SteamAPI_ISteamNetworkingUtils_GetPOPList(ISteamNetworkingUtils * self,SteamNetworkingPOPID * list,int nListSz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940703"></a>

## SteamAPI_ISteamNetworkingUtils_GetLocalTimestamp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1069 · prototype

```
S_API SteamNetworkingMicroseconds SteamAPI_ISteamNetworkingUtils_GetLocalTimestamp(ISteamNetworkingUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940704"></a>

## SteamAPI_ISteamNetworkingUtils_SetDebugOutputFunction

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1070 · prototype

```
S_API void SteamAPI_ISteamNetworkingUtils_SetDebugOutputFunction(ISteamNetworkingUtils * self,ESteamNetworkingSocketsDebugOutputType eDetailLevel,FSteamNetworkingSocketsDebugOutput pfnFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940705"></a>

## SteamAPI_ISteamNetworkingUtils_IsFakeIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1071 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_IsFakeIPv4(ISteamNetworkingUtils * self,uint32 nIPv4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940706"></a>

## SteamAPI_ISteamNetworkingUtils_GetIPv4FakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1072 · prototype

```
S_API ESteamNetworkingFakeIPType SteamAPI_ISteamNetworkingUtils_GetIPv4FakeIPType(ISteamNetworkingUtils * self,uint32 nIPv4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940707"></a>

## SteamAPI_ISteamNetworkingUtils_GetRealIdentityForFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1073 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingUtils_GetRealIdentityForFakeIP(ISteamNetworkingUtils * self,const SteamNetworkingIPAddr & fakeIP,SteamNetworkingIdentity * pOutRealIdentity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940708"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValueInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1074 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValueInt32(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eValue,int32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940709"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValueFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1075 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValueFloat(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eValue,float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940710"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValueString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1076 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValueString(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eValue,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940711"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValuePtr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1077 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalConfigValuePtr(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eValue,void * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940712"></a>

## SteamAPI_ISteamNetworkingUtils_SetConnectionConfigValueInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1078 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetConnectionConfigValueInt32(ISteamNetworkingUtils * self,HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,int32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940713"></a>

## SteamAPI_ISteamNetworkingUtils_SetConnectionConfigValueFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1079 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetConnectionConfigValueFloat(ISteamNetworkingUtils * self,HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940714"></a>

## SteamAPI_ISteamNetworkingUtils_SetConnectionConfigValueString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1080 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetConnectionConfigValueString(ISteamNetworkingUtils * self,HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940715"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_SteamNetConnectionStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1081 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_SteamNetConnectionStatusChanged(ISteamNetworkingUtils * self,FnSteamNetConnectionStatusChanged fnCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940716"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_SteamNetAuthenticationStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1082 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_SteamNetAuthenticationStatusChanged(ISteamNetworkingUtils * self,FnSteamNetAuthenticationStatusChanged fnCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940717"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_SteamRelayNetworkStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1083 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_SteamRelayNetworkStatusChanged(ISteamNetworkingUtils * self,FnSteamRelayNetworkStatusChanged fnCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940718"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_FakeIPResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1084 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_FakeIPResult(ISteamNetworkingUtils * self,FnSteamNetworkingFakeIPResult fnCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940719"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_MessagesSessionRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1085 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_MessagesSessionRequest(ISteamNetworkingUtils * self,FnSteamNetworkingMessagesSessionRequest fnCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940720"></a>

## SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_MessagesSessionFailed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1086 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetGlobalCallback_MessagesSessionFailed(ISteamNetworkingUtils * self,FnSteamNetworkingMessagesSessionFailed fnCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940721"></a>

## SteamAPI_ISteamNetworkingUtils_SetConfigValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1087 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetConfigValue(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eValue,ESteamNetworkingConfigScope eScopeType,intptr_t scopeObj,ESteamNetworkingConfigDataType eDataType,const void * pArg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940722"></a>

## SteamAPI_ISteamNetworkingUtils_SetConfigValueStruct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1088 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SetConfigValueStruct(ISteamNetworkingUtils * self,const SteamNetworkingConfigValue_t & opt,ESteamNetworkingConfigScope eScopeType,intptr_t scopeObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940723"></a>

## SteamAPI_ISteamNetworkingUtils_GetConfigValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1089 · prototype

```
S_API ESteamNetworkingGetConfigValueResult SteamAPI_ISteamNetworkingUtils_GetConfigValue(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eValue,ESteamNetworkingConfigScope eScopeType,intptr_t scopeObj,ESteamNetworkingConfigDataType * pOutDataType,void * pResult,size_t * cbResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940724"></a>

## SteamAPI_ISteamNetworkingUtils_GetConfigValueInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1090 · prototype

```
S_API const char * SteamAPI_ISteamNetworkingUtils_GetConfigValueInfo(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eValue,ESteamNetworkingConfigDataType * pOutDataType,ESteamNetworkingConfigScope * pOutScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940725"></a>

## SteamAPI_ISteamNetworkingUtils_IterateGenericEditableConfigValues

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1091 · prototype

```
S_API ESteamNetworkingConfigValue SteamAPI_ISteamNetworkingUtils_IterateGenericEditableConfigValues(ISteamNetworkingUtils * self,ESteamNetworkingConfigValue eCurrent,bool bEnumerateDevVars)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940726"></a>

## SteamAPI_ISteamNetworkingUtils_SteamNetworkingIPAddr_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1092 · prototype

```
S_API void SteamAPI_ISteamNetworkingUtils_SteamNetworkingIPAddr_ToString(ISteamNetworkingUtils * self,const SteamNetworkingIPAddr & addr,char * buf,uint32 cbBuf,bool bWithPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940727"></a>

## SteamAPI_ISteamNetworkingUtils_SteamNetworkingIPAddr_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1093 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SteamNetworkingIPAddr_ParseString(ISteamNetworkingUtils * self,SteamNetworkingIPAddr * pAddr,const char * pszStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940728"></a>

## SteamAPI_ISteamNetworkingUtils_SteamNetworkingIPAddr_GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1094 · prototype

```
S_API ESteamNetworkingFakeIPType SteamAPI_ISteamNetworkingUtils_SteamNetworkingIPAddr_GetFakeIPType(ISteamNetworkingUtils * self,const SteamNetworkingIPAddr & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940729"></a>

## SteamAPI_ISteamNetworkingUtils_SteamNetworkingIdentity_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1095 · prototype

```
S_API void SteamAPI_ISteamNetworkingUtils_SteamNetworkingIdentity_ToString(ISteamNetworkingUtils * self,const SteamNetworkingIdentity & identity,char * buf,uint32 cbBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940730"></a>

## SteamAPI_ISteamNetworkingUtils_SteamNetworkingIdentity_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1096 · prototype

```
S_API bool SteamAPI_ISteamNetworkingUtils_SteamNetworkingIdentity_ParseString(ISteamNetworkingUtils * self,SteamNetworkingIdentity * pIdentity,const char * pszStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940731"></a>

## SteamAPI_SteamGameServer_v015

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1101 · prototype

```
S_API ISteamGameServer * SteamAPI_SteamGameServer_v015()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940732"></a>

## SteamAPI_SteamGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1103 · function

```
ISteamGameServer * SteamAPI_SteamGameServer()
```

Возвращает результат SteamAPI_SteamGameServer_v015 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1103–1103

```
1103 Возвращает SteamAPI_SteamGameServer_v015()
```

<a id="sym-1940733"></a>

## SteamAPI_ISteamGameServer_SetProduct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1104 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetProduct(ISteamGameServer * self,const char * pszProduct)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940734"></a>

## SteamAPI_ISteamGameServer_SetGameDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1105 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetGameDescription(ISteamGameServer * self,const char * pszGameDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940735"></a>

## SteamAPI_ISteamGameServer_SetModDir

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1106 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetModDir(ISteamGameServer * self,const char * pszModDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940736"></a>

## SteamAPI_ISteamGameServer_SetDedicatedServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1107 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetDedicatedServer(ISteamGameServer * self,bool bDedicated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940737"></a>

## SteamAPI_ISteamGameServer_LogOn

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1108 · prototype

```
S_API void SteamAPI_ISteamGameServer_LogOn(ISteamGameServer * self,const char * pszToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940738"></a>

## SteamAPI_ISteamGameServer_LogOnAnonymous

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1109 · prototype

```
S_API void SteamAPI_ISteamGameServer_LogOnAnonymous(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940739"></a>

## SteamAPI_ISteamGameServer_LogOff

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1110 · prototype

```
S_API void SteamAPI_ISteamGameServer_LogOff(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940740"></a>

## SteamAPI_ISteamGameServer_BLoggedOn

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1111 · prototype

```
S_API bool SteamAPI_ISteamGameServer_BLoggedOn(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940741"></a>

## SteamAPI_ISteamGameServer_BSecure

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1112 · prototype

```
S_API bool SteamAPI_ISteamGameServer_BSecure(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940742"></a>

## SteamAPI_ISteamGameServer_GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1113 · prototype

```
S_API uint64_steamid SteamAPI_ISteamGameServer_GetSteamID(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940743"></a>

## SteamAPI_ISteamGameServer_WasRestartRequested

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1114 · prototype

```
S_API bool SteamAPI_ISteamGameServer_WasRestartRequested(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940744"></a>

## SteamAPI_ISteamGameServer_SetMaxPlayerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1115 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetMaxPlayerCount(ISteamGameServer * self,int cPlayersMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940745"></a>

## SteamAPI_ISteamGameServer_SetBotPlayerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1116 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetBotPlayerCount(ISteamGameServer * self,int cBotplayers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940746"></a>

## SteamAPI_ISteamGameServer_SetServerName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1117 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetServerName(ISteamGameServer * self,const char * pszServerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940747"></a>

## SteamAPI_ISteamGameServer_SetMapName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1118 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetMapName(ISteamGameServer * self,const char * pszMapName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940748"></a>

## SteamAPI_ISteamGameServer_SetPasswordProtected

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1119 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetPasswordProtected(ISteamGameServer * self,bool bPasswordProtected)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940749"></a>

## SteamAPI_ISteamGameServer_SetSpectatorPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1120 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetSpectatorPort(ISteamGameServer * self,uint16 unSpectatorPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940750"></a>

## SteamAPI_ISteamGameServer_SetSpectatorServerName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1121 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetSpectatorServerName(ISteamGameServer * self,const char * pszSpectatorServerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940751"></a>

## SteamAPI_ISteamGameServer_ClearAllKeyValues

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1122 · prototype

```
S_API void SteamAPI_ISteamGameServer_ClearAllKeyValues(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940752"></a>

## SteamAPI_ISteamGameServer_SetKeyValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1123 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetKeyValue(ISteamGameServer * self,const char * pKey,const char * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940753"></a>

## SteamAPI_ISteamGameServer_SetGameTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1124 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetGameTags(ISteamGameServer * self,const char * pchGameTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940754"></a>

## SteamAPI_ISteamGameServer_SetGameData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1125 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetGameData(ISteamGameServer * self,const char * pchGameData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940755"></a>

## SteamAPI_ISteamGameServer_SetRegion

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1126 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetRegion(ISteamGameServer * self,const char * pszRegion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940756"></a>

## SteamAPI_ISteamGameServer_SetAdvertiseServerActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1127 · prototype

```
S_API void SteamAPI_ISteamGameServer_SetAdvertiseServerActive(ISteamGameServer * self,bool bActive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940757"></a>

## SteamAPI_ISteamGameServer_GetAuthSessionTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1128 · prototype

```
S_API HAuthTicket SteamAPI_ISteamGameServer_GetAuthSessionTicket(ISteamGameServer * self,void * pTicket,int cbMaxTicket,uint32 * pcbTicket,const SteamNetworkingIdentity * pSnid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940758"></a>

## SteamAPI_ISteamGameServer_BeginAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1129 · prototype

```
S_API EBeginAuthSessionResult SteamAPI_ISteamGameServer_BeginAuthSession(ISteamGameServer * self,const void * pAuthTicket,int cbAuthTicket,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940759"></a>

## SteamAPI_ISteamGameServer_EndAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1130 · prototype

```
S_API void SteamAPI_ISteamGameServer_EndAuthSession(ISteamGameServer * self,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940760"></a>

## SteamAPI_ISteamGameServer_CancelAuthTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1131 · prototype

```
S_API void SteamAPI_ISteamGameServer_CancelAuthTicket(ISteamGameServer * self,HAuthTicket hAuthTicket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940761"></a>

## SteamAPI_ISteamGameServer_UserHasLicenseForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1132 · prototype

```
S_API EUserHasLicenseForAppResult SteamAPI_ISteamGameServer_UserHasLicenseForApp(ISteamGameServer * self,uint64_steamid steamID,AppId_t appID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940762"></a>

## SteamAPI_ISteamGameServer_RequestUserGroupStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1133 · prototype

```
S_API bool SteamAPI_ISteamGameServer_RequestUserGroupStatus(ISteamGameServer * self,uint64_steamid steamIDUser,uint64_steamid steamIDGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940763"></a>

## SteamAPI_ISteamGameServer_GetGameplayStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1134 · prototype

```
S_API void SteamAPI_ISteamGameServer_GetGameplayStats(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940764"></a>

## SteamAPI_ISteamGameServer_GetServerReputation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1135 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamGameServer_GetServerReputation(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940765"></a>

## SteamAPI_ISteamGameServer_GetPublicIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1136 · prototype

```
S_API SteamIPAddress_t SteamAPI_ISteamGameServer_GetPublicIP(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940766"></a>

## SteamAPI_ISteamGameServer_HandleIncomingPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1137 · prototype

```
S_API bool SteamAPI_ISteamGameServer_HandleIncomingPacket(ISteamGameServer * self,const void * pData,int cbData,uint32 srcIP,uint16 srcPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940767"></a>

## SteamAPI_ISteamGameServer_GetNextOutgoingPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1138 · prototype

```
S_API int SteamAPI_ISteamGameServer_GetNextOutgoingPacket(ISteamGameServer * self,void * pOut,int cbMaxOut,uint32 * pNetAdr,uint16 * pPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940768"></a>

## SteamAPI_ISteamGameServer_AssociateWithClan

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1139 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamGameServer_AssociateWithClan(ISteamGameServer * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940769"></a>

## SteamAPI_ISteamGameServer_ComputeNewPlayerCompatibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1140 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamGameServer_ComputeNewPlayerCompatibility(ISteamGameServer * self,uint64_steamid steamIDNewPlayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940770"></a>

## SteamAPI_ISteamGameServer_SendUserConnectAndAuthenticate_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1141 · prototype

```
S_API bool SteamAPI_ISteamGameServer_SendUserConnectAndAuthenticate_DEPRECATED(ISteamGameServer * self,uint32 unIPClient,const void * pvAuthBlob,uint32 cubAuthBlobSize,CSteamID * pSteamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940771"></a>

## SteamAPI_ISteamGameServer_CreateUnauthenticatedUserConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1142 · prototype

```
S_API uint64_steamid SteamAPI_ISteamGameServer_CreateUnauthenticatedUserConnection(ISteamGameServer * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940772"></a>

## SteamAPI_ISteamGameServer_SendUserDisconnect_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1143 · prototype

```
S_API void SteamAPI_ISteamGameServer_SendUserDisconnect_DEPRECATED(ISteamGameServer * self,uint64_steamid steamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940773"></a>

## SteamAPI_ISteamGameServer_BUpdateUserData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1144 · prototype

```
S_API bool SteamAPI_ISteamGameServer_BUpdateUserData(ISteamGameServer * self,uint64_steamid steamIDUser,const char * pchPlayerName,uint32 uScore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940774"></a>

## SteamAPI_SteamGameServerStats_v001

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1149 · prototype

```
S_API ISteamGameServerStats * SteamAPI_SteamGameServerStats_v001()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1940775"></a>

## SteamAPI_SteamGameServerStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1151 · function

```
ISteamGameServerStats * SteamAPI_SteamGameServerStats()
```

Возвращает результат SteamAPI_SteamGameServerStats_v001 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1151–1151

```
1151 Возвращает SteamAPI_SteamGameServerStats_v001()
```

<a id="sym-1940776"></a>

## SteamAPI_ISteamGameServerStats_RequestUserStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1152 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamGameServerStats_RequestUserStats(ISteamGameServerStats * self,uint64_steamid steamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940777"></a>

## SteamAPI_ISteamGameServerStats_GetUserStatInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1153 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_GetUserStatInt32(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName,int32 * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940778"></a>

## SteamAPI_ISteamGameServerStats_GetUserStatFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1154 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_GetUserStatFloat(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName,float * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940779"></a>

## SteamAPI_ISteamGameServerStats_GetUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1155 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_GetUserAchievement(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName,bool * pbAchieved)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940780"></a>

## SteamAPI_ISteamGameServerStats_SetUserStatInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1156 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_SetUserStatInt32(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName,int32 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940781"></a>

## SteamAPI_ISteamGameServerStats_SetUserStatFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1157 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_SetUserStatFloat(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName,float fData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940782"></a>

## SteamAPI_ISteamGameServerStats_UpdateUserAvgRateStat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1158 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_UpdateUserAvgRateStat(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName,float flCountThisSession,double dSessionLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940783"></a>

## SteamAPI_ISteamGameServerStats_SetUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1159 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_SetUserAchievement(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940784"></a>

## SteamAPI_ISteamGameServerStats_ClearUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1160 · prototype

```
S_API bool SteamAPI_ISteamGameServerStats_ClearUserAchievement(ISteamGameServerStats * self,uint64_steamid steamIDUser,const char * pchName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940785"></a>

## SteamAPI_ISteamGameServerStats_StoreUserStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1161 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamGameServerStats_StoreUserStats(ISteamGameServerStats * self,uint64_steamid steamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940786"></a>

## SteamAPI_ISteamNetworkingFakeUDPPort_DestroyFakeUDPPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1164 · prototype

```
S_API void SteamAPI_ISteamNetworkingFakeUDPPort_DestroyFakeUDPPort(ISteamNetworkingFakeUDPPort * self)
```

Комментарий исходника

```
ISteamNetworkingFakeUDPPort
```

<a id="sym-1940787"></a>

## SteamAPI_ISteamNetworkingFakeUDPPort_SendMessageToFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1165 · prototype

```
S_API EResult SteamAPI_ISteamNetworkingFakeUDPPort_SendMessageToFakeIP(ISteamNetworkingFakeUDPPort * self,const SteamNetworkingIPAddr & remoteAddress,const void * pData,uint32 cbData,int nSendFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940788"></a>

## SteamAPI_ISteamNetworkingFakeUDPPort_ReceiveMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1166 · prototype

```
S_API int SteamAPI_ISteamNetworkingFakeUDPPort_ReceiveMessages(ISteamNetworkingFakeUDPPort * self,SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940789"></a>

## SteamAPI_ISteamNetworkingFakeUDPPort_ScheduleCleanup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1167 · prototype

```
S_API void SteamAPI_ISteamNetworkingFakeUDPPort_ScheduleCleanup(ISteamNetworkingFakeUDPPort * self,const SteamNetworkingIPAddr & remoteAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940790"></a>

## SteamAPI_SteamIPAddress_t_IsSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1170 · prototype

```
S_API bool SteamAPI_SteamIPAddress_t_IsSet(SteamIPAddress_t * self)
```

Комментарий исходника

```
SteamIPAddress_t
```

<a id="sym-1940791"></a>

## SteamAPI_MatchMakingKeyValuePair_t_Construct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1173 · prototype

```
S_API void SteamAPI_MatchMakingKeyValuePair_t_Construct(MatchMakingKeyValuePair_t * self)
```

Комментарий исходника

```
MatchMakingKeyValuePair_t
```

<a id="sym-1940792"></a>

## SteamAPI_servernetadr_t_Construct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1176 · prototype

```
S_API void SteamAPI_servernetadr_t_Construct(servernetadr_t * self)
```

Комментарий исходника

```
servernetadr_t
```

<a id="sym-1940793"></a>

## SteamAPI_servernetadr_t_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1177 · prototype

```
S_API void SteamAPI_servernetadr_t_Init(servernetadr_t * self,unsigned int ip,uint16 usQueryPort,uint16 usConnectionPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940794"></a>

## SteamAPI_servernetadr_t_GetQueryPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1178 · prototype

```
S_API uint16 SteamAPI_servernetadr_t_GetQueryPort(servernetadr_t * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940795"></a>

## SteamAPI_servernetadr_t_SetQueryPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1179 · prototype

```
S_API void SteamAPI_servernetadr_t_SetQueryPort(servernetadr_t * self,uint16 usPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940796"></a>

## SteamAPI_servernetadr_t_GetConnectionPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1180 · prototype

```
S_API uint16 SteamAPI_servernetadr_t_GetConnectionPort(servernetadr_t * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940797"></a>

## SteamAPI_servernetadr_t_SetConnectionPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1181 · prototype

```
S_API void SteamAPI_servernetadr_t_SetConnectionPort(servernetadr_t * self,uint16 usPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940798"></a>

## SteamAPI_servernetadr_t_GetIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1182 · prototype

```
S_API uint32 SteamAPI_servernetadr_t_GetIP(servernetadr_t * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940799"></a>

## SteamAPI_servernetadr_t_SetIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1183 · prototype

```
S_API void SteamAPI_servernetadr_t_SetIP(servernetadr_t * self,uint32 unIP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940800"></a>

## SteamAPI_servernetadr_t_GetConnectionAddressString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1184 · prototype

```
S_API const char * SteamAPI_servernetadr_t_GetConnectionAddressString(servernetadr_t * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940801"></a>

## SteamAPI_servernetadr_t_GetQueryAddressString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1185 · prototype

```
S_API const char * SteamAPI_servernetadr_t_GetQueryAddressString(servernetadr_t * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940802"></a>

## SteamAPI_servernetadr_t_IsLessThan

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1186 · prototype

```
S_API bool SteamAPI_servernetadr_t_IsLessThan(servernetadr_t * self,const servernetadr_t & netadr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940803"></a>

## SteamAPI_servernetadr_t_Assign

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1187 · prototype

```
S_API void SteamAPI_servernetadr_t_Assign(servernetadr_t * self,const servernetadr_t & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940804"></a>

## SteamAPI_gameserveritem_t_Construct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1190 · prototype

```
S_API void SteamAPI_gameserveritem_t_Construct(gameserveritem_t * self)
```

Комментарий исходника

```
gameserveritem_t
```

<a id="sym-1940805"></a>

## SteamAPI_gameserveritem_t_GetName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1191 · prototype

```
S_API const char * SteamAPI_gameserveritem_t_GetName(gameserveritem_t * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940806"></a>

## SteamAPI_gameserveritem_t_SetName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1192 · prototype

```
S_API void SteamAPI_gameserveritem_t_SetName(gameserveritem_t * self,const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940807"></a>

## SteamAPI_SteamNetworkingIPAddr_Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1195 · prototype

```
S_API void SteamAPI_SteamNetworkingIPAddr_Clear(SteamNetworkingIPAddr * self)
```

Комментарий исходника

```
SteamNetworkingIPAddr
```

<a id="sym-1940808"></a>

## SteamAPI_SteamNetworkingIPAddr_IsIPv6AllZeros

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1196 · prototype

```
S_API bool SteamAPI_SteamNetworkingIPAddr_IsIPv6AllZeros(SteamNetworkingIPAddr * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940809"></a>

## SteamAPI_SteamNetworkingIPAddr_SetIPv6

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1197 · prototype

```
S_API void SteamAPI_SteamNetworkingIPAddr_SetIPv6(SteamNetworkingIPAddr * self,const uint8 * ipv6,uint16 nPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940810"></a>

## SteamAPI_SteamNetworkingIPAddr_SetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1198 · prototype

```
S_API void SteamAPI_SteamNetworkingIPAddr_SetIPv4(SteamNetworkingIPAddr * self,uint32 nIP,uint16 nPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940811"></a>

## SteamAPI_SteamNetworkingIPAddr_IsIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1199 · prototype

```
S_API bool SteamAPI_SteamNetworkingIPAddr_IsIPv4(SteamNetworkingIPAddr * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940812"></a>

## SteamAPI_SteamNetworkingIPAddr_GetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1200 · prototype

```
S_API uint32 SteamAPI_SteamNetworkingIPAddr_GetIPv4(SteamNetworkingIPAddr * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940813"></a>

## SteamAPI_SteamNetworkingIPAddr_SetIPv6LocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1201 · prototype

```
S_API void SteamAPI_SteamNetworkingIPAddr_SetIPv6LocalHost(SteamNetworkingIPAddr * self,uint16 nPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940814"></a>

## SteamAPI_SteamNetworkingIPAddr_IsLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1202 · prototype

```
S_API bool SteamAPI_SteamNetworkingIPAddr_IsLocalHost(SteamNetworkingIPAddr * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940815"></a>

## SteamAPI_SteamNetworkingIPAddr_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1203 · prototype

```
S_API void SteamAPI_SteamNetworkingIPAddr_ToString(SteamNetworkingIPAddr * self,char * buf,uint32 cbBuf,bool bWithPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940816"></a>

## SteamAPI_SteamNetworkingIPAddr_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1204 · prototype

```
S_API bool SteamAPI_SteamNetworkingIPAddr_ParseString(SteamNetworkingIPAddr * self,const char * pszStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940817"></a>

## SteamAPI_SteamNetworkingIPAddr_IsEqualTo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1205 · prototype

```
S_API bool SteamAPI_SteamNetworkingIPAddr_IsEqualTo(SteamNetworkingIPAddr * self,const SteamNetworkingIPAddr & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940818"></a>

## SteamAPI_SteamNetworkingIPAddr_GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1206 · prototype

```
S_API ESteamNetworkingFakeIPType SteamAPI_SteamNetworkingIPAddr_GetFakeIPType(SteamNetworkingIPAddr * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940819"></a>

## SteamAPI_SteamNetworkingIPAddr_IsFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1207 · prototype

```
S_API bool SteamAPI_SteamNetworkingIPAddr_IsFakeIP(SteamNetworkingIPAddr * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940820"></a>

## SteamAPI_SteamNetworkingIdentity_Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1210 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_Clear(SteamNetworkingIdentity * self)
```

Комментарий исходника

```
SteamNetworkingIdentity
```

<a id="sym-1940821"></a>

## SteamAPI_SteamNetworkingIdentity_IsInvalid

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1211 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_IsInvalid(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940822"></a>

## SteamAPI_SteamNetworkingIdentity_SetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1212 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_SetSteamID(SteamNetworkingIdentity * self,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940823"></a>

## SteamAPI_SteamNetworkingIdentity_GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1213 · prototype

```
S_API uint64_steamid SteamAPI_SteamNetworkingIdentity_GetSteamID(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940824"></a>

## SteamAPI_SteamNetworkingIdentity_SetSteamID64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1214 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_SetSteamID64(SteamNetworkingIdentity * self,uint64 steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940825"></a>

## SteamAPI_SteamNetworkingIdentity_GetSteamID64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1215 · prototype

```
S_API uint64 SteamAPI_SteamNetworkingIdentity_GetSteamID64(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940826"></a>

## SteamAPI_SteamNetworkingIdentity_SetXboxPairwiseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1216 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_SetXboxPairwiseID(SteamNetworkingIdentity * self,const char * pszString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940827"></a>

## SteamAPI_SteamNetworkingIdentity_GetXboxPairwiseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1217 · prototype

```
S_API const char * SteamAPI_SteamNetworkingIdentity_GetXboxPairwiseID(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940828"></a>

## SteamAPI_SteamNetworkingIdentity_SetPSNID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1218 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_SetPSNID(SteamNetworkingIdentity * self,uint64 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940829"></a>

## SteamAPI_SteamNetworkingIdentity_GetPSNID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1219 · prototype

```
S_API uint64 SteamAPI_SteamNetworkingIdentity_GetPSNID(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940830"></a>

## SteamAPI_SteamNetworkingIdentity_SetIPAddr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1220 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_SetIPAddr(SteamNetworkingIdentity * self,const SteamNetworkingIPAddr & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940831"></a>

## SteamAPI_SteamNetworkingIdentity_GetIPAddr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1221 · prototype

```
S_API const SteamNetworkingIPAddr * SteamAPI_SteamNetworkingIdentity_GetIPAddr(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940832"></a>

## SteamAPI_SteamNetworkingIdentity_SetIPv4Addr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1222 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_SetIPv4Addr(SteamNetworkingIdentity * self,uint32 nIPv4,uint16 nPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940833"></a>

## SteamAPI_SteamNetworkingIdentity_GetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1223 · prototype

```
S_API uint32 SteamAPI_SteamNetworkingIdentity_GetIPv4(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940834"></a>

## SteamAPI_SteamNetworkingIdentity_GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1224 · prototype

```
S_API ESteamNetworkingFakeIPType SteamAPI_SteamNetworkingIdentity_GetFakeIPType(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940835"></a>

## SteamAPI_SteamNetworkingIdentity_IsFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1225 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_IsFakeIP(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940836"></a>

## SteamAPI_SteamNetworkingIdentity_SetLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1226 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_SetLocalHost(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940837"></a>

## SteamAPI_SteamNetworkingIdentity_IsLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1227 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_IsLocalHost(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940838"></a>

## SteamAPI_SteamNetworkingIdentity_SetGenericString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1228 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_SetGenericString(SteamNetworkingIdentity * self,const char * pszString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940839"></a>

## SteamAPI_SteamNetworkingIdentity_GetGenericString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1229 · prototype

```
S_API const char * SteamAPI_SteamNetworkingIdentity_GetGenericString(SteamNetworkingIdentity * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940840"></a>

## SteamAPI_SteamNetworkingIdentity_SetGenericBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1230 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_SetGenericBytes(SteamNetworkingIdentity * self,const void * data,uint32 cbLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940841"></a>

## SteamAPI_SteamNetworkingIdentity_GetGenericBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1231 · prototype

```
S_API const uint8 * SteamAPI_SteamNetworkingIdentity_GetGenericBytes(SteamNetworkingIdentity * self,int & cbLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940842"></a>

## SteamAPI_SteamNetworkingIdentity_IsEqualTo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1232 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_IsEqualTo(SteamNetworkingIdentity * self,const SteamNetworkingIdentity & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940843"></a>

## SteamAPI_SteamNetworkingIdentity_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1233 · prototype

```
S_API void SteamAPI_SteamNetworkingIdentity_ToString(SteamNetworkingIdentity * self,char * buf,uint32 cbBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940844"></a>

## SteamAPI_SteamNetworkingIdentity_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1234 · prototype

```
S_API bool SteamAPI_SteamNetworkingIdentity_ParseString(SteamNetworkingIdentity * self,const char * pszStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940845"></a>

## SteamAPI_SteamNetworkingMessage_t_Release

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1237 · prototype

```
S_API void SteamAPI_SteamNetworkingMessage_t_Release(SteamNetworkingMessage_t * self)
```

Комментарий исходника

```
SteamNetworkingMessage_t
```

<a id="sym-1940846"></a>

## SteamAPI_SteamNetworkingConfigValue_t_SetInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1240 · prototype

```
S_API void SteamAPI_SteamNetworkingConfigValue_t_SetInt32(SteamNetworkingConfigValue_t * self,ESteamNetworkingConfigValue eVal,int32_t data)
```

Комментарий исходника

```
SteamNetworkingConfigValue_t
```

<a id="sym-1940847"></a>

## SteamAPI_SteamNetworkingConfigValue_t_SetInt64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1241 · prototype

```
S_API void SteamAPI_SteamNetworkingConfigValue_t_SetInt64(SteamNetworkingConfigValue_t * self,ESteamNetworkingConfigValue eVal,int64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940848"></a>

## SteamAPI_SteamNetworkingConfigValue_t_SetFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1242 · prototype

```
S_API void SteamAPI_SteamNetworkingConfigValue_t_SetFloat(SteamNetworkingConfigValue_t * self,ESteamNetworkingConfigValue eVal,float data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940849"></a>

## SteamAPI_SteamNetworkingConfigValue_t_SetPtr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1243 · prototype

```
S_API void SteamAPI_SteamNetworkingConfigValue_t_SetPtr(SteamNetworkingConfigValue_t * self,ESteamNetworkingConfigValue eVal,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940850"></a>

## SteamAPI_SteamNetworkingConfigValue_t_SetString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1244 · prototype

```
S_API void SteamAPI_SteamNetworkingConfigValue_t_SetString(SteamNetworkingConfigValue_t * self,ESteamNetworkingConfigValue eVal,const char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940851"></a>

## SteamAPI_SteamDatagramHostedAddress_Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1247 · prototype

```
S_API void SteamAPI_SteamDatagramHostedAddress_Clear(SteamDatagramHostedAddress * self)
```

Комментарий исходника

```
SteamDatagramHostedAddress
```

<a id="sym-1940852"></a>

## SteamAPI_SteamDatagramHostedAddress_GetPopID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1248 · prototype

```
S_API SteamNetworkingPOPID SteamAPI_SteamDatagramHostedAddress_GetPopID(SteamDatagramHostedAddress * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940853"></a>

## SteamAPI_SteamDatagramHostedAddress_SetDevAddress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 1249 · prototype

```
S_API void SteamAPI_SteamDatagramHostedAddress_SetDevAddress(SteamDatagramHostedAddress * self,uint32 nIP,uint16 nPort,SteamNetworkingPOPID popid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940854"></a>

## SteamAPI_GetHSteamPipe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 17 · prototype

```
S_API HSteamPipe S_CALLTYPE SteamAPI_GetHSteamPipe()
```

Комментарий исходника

```
Internal functions used to locate/create interfaces
```

<a id="sym-1940855"></a>

## SteamAPI_GetHSteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 18 · prototype

```
S_API HSteamUser S_CALLTYPE SteamAPI_GetHSteamUser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1940856"></a>

## SteamGameServer_GetHSteamPipe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 19 · prototype

```
S_API HSteamPipe S_CALLTYPE SteamGameServer_GetHSteamPipe()
```

Реализация для этой записи пока не установлена.

<a id="sym-1940857"></a>

## SteamGameServer_GetHSteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 20 · prototype

```
S_API HSteamUser S_CALLTYPE SteamGameServer_GetHSteamUser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1940858"></a>

## SteamInternal_ContextInit

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 21 · prototype

```
S_API void * S_CALLTYPE SteamInternal_ContextInit(void * pContextInitData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940859"></a>

## SteamInternal_CreateInterface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 22 · prototype

```
S_API void * S_CALLTYPE SteamInternal_CreateInterface(const char * ver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940860"></a>

## SteamInternal_FindOrCreateUserInterface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 23 · prototype

```
S_API void * S_CALLTYPE SteamInternal_FindOrCreateUserInterface(HSteamUser hSteamUser,const char * pszVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940861"></a>

## SteamInternal_FindOrCreateGameServerInterface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 24 · prototype

```
S_API void * S_CALLTYPE SteamInternal_FindOrCreateGameServerInterface(HSteamUser hSteamUser,const char * pszVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940862"></a>

## SteamAPI_RegisterCallback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 51 · prototype

```
S_API void S_CALLTYPE SteamAPI_RegisterCallback(class CCallbackBase * pCallback,int iCallback)
```

Комментарий исходника

```
Internal functions used by the utility CCallback objects to receive callbacks
```

<a id="sym-1940863"></a>

## SteamAPI_UnregisterCallback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 52 · prototype

```
S_API void S_CALLTYPE SteamAPI_UnregisterCallback(class CCallbackBase * pCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940864"></a>

## SteamAPI_RegisterCallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 54 · prototype

```
S_API void S_CALLTYPE SteamAPI_RegisterCallResult(class CCallbackBase * pCallback,SteamAPICall_t hAPICall)
```

Комментарий исходника

```
Internal functions used by the utility CCallResult objects to receive async call results
```

<a id="sym-1940865"></a>

## SteamAPI_UnregisterCallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 55 · prototype

```
S_API void S_CALLTYPE SteamAPI_UnregisterCallResult(class CCallbackBase * pCallback,SteamAPICall_t hAPICall)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940866"></a>

## CCallResult::CCallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 79 · function

```
CCallResult::CCallResult()
```

AST · строки 79–85

```
81 Записывает в m_hAPICall значение k_uAPICallInvalid
82 Записывает в m_pObj значение nullptr
83 Записывает в m_Func значение nullptr
84 Записывает в m_iCallback значение P::k_iCallback
```

<a id="sym-1940867"></a>

## CCallResult::Set

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 88 · function

```
void CCallResult::Set(SteamAPICall_t hAPICall,T * p,func_t func)
```

AST · строки 88–99

```
90 Если ( m_hAPICall )
91   Вызывает SteamAPI_UnregisterCallResult( this, m_hAPICall )
93 Записывает в m_hAPICall значение hAPICall
94 Записывает в m_pObj значение p
95 Записывает в m_Func значение func
97 Если ( hAPICall )
98   Вызывает SteamAPI_RegisterCallResult( this, hAPICall )
```

<a id="sym-1940868"></a>

## CCallResult::IsActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 102 · function

```
bool CCallResult::IsActive() const
```

AST · строки 102–105

```
104 Возвращает (m_hAPICall != k_uAPICallInvalid)
```

<a id="sym-1940869"></a>

## CCallResult::Cancel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 108 · function

```
void CCallResult::Cancel()
```

AST · строки 108–115

```
110 Если ( m_hAPICall != k_uAPICallInvalid )
112   Вызывает SteamAPI_UnregisterCallResult( this, m_hAPICall )
113   Записывает в m_hAPICall значение k_uAPICallInvalid
```

<a id="sym-1940870"></a>

## CCallResult::~CCallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 118 · function

```
CCallResult::~CCallResult()
```

Передаёт управление Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает Cancel()
```

<a id="sym-1940871"></a>

## CCallResult::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 124 · function

```
void CCallResult::Run(void * pvParam)
```

AST с фрагментами · строки 124–128

```
126 Записывает в m_hAPICall значение k_uAPICallInvalid
127 Операция — (m_pObj->*m_Func)((P *)pvParam, false)
```

<a id="sym-1940872"></a>

## CCallResult::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 131 · function

```
void CCallResult::Run(void * pvParam,bool bIOFailure,SteamAPICall_t hSteamAPICall)
```

AST с фрагментами · строки 131–138

```
133 Если ( hSteamAPICall == m_hAPICall )
135   Записывает в m_hAPICall значение k_uAPICallInvalid
136   Операция — (m_pObj->*m_Func)((P *)pvParam, bIOFailure)
```

<a id="sym-1940873"></a>

## CCallback::CCallback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 141 · function

```
CCallback::CCallback(T * pObj,func_t func)
```

AST · строки 141–149

```
142 Инициализирует — : m_pObj( nullptr ), m_Func( nullptr )
144 Если ( bGameserver )
146   Вызывает this->SetGameserverFlag()
148 Вызывает Register( pObj, func )
```

<a id="sym-1940874"></a>

## CCallback::Register

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 152 · function

```
void CCallback::Register(T * pObj,func_t func)
```

AST · строки 152–164

```
154 Если ( !pObj || !func )
155   Завершает вызов без значения
157 Если ( this->m_nCallbackFlags & CCallbackBase::k_ECallbackFlagsRegistered )
158   Вызывает Unregister()
160 Записывает в m_pObj значение pObj
161 Записывает в m_Func значение func
163 Вызывает SteamAPI_RegisterCallback( this, P::k_iCallback )
```

<a id="sym-1940875"></a>

## CCallback::Unregister

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 167 · function

```
void CCallback::Unregister()
```

Передаёт управление SteamAPI_UnregisterCallback с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 167–171

```
170 Вызывает SteamAPI_UnregisterCallback( this )
```

<a id="sym-1940876"></a>

## CCallback::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_internal.h, строка 174 · function

```
void CCallback::Run(void * pvParam)
```

AST с фрагментами · строки 174–177

```
176 Операция — (m_pObj->*m_Func)((P *)pvParam)
```

<a id="sym-1940877"></a>

## SteamGameServer_InitEx

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 54 · prototype

```
ESteamAPIInitResult SteamGameServer_InitEx(uint32 unIP,uint16 usGamePort,uint16 usQueryPort,EServerMode eServerMode,const char * pchVersionString,SteamErrMsg * pOutErrMsg)
```

[Разбор связанной реализации](symbols-1941.md#sym-1940884)

Комментарий исходника

```
Initialize SteamGameServer client and interface objects, and set server properties which may not be changed.

After calling this function, you should set any additional server parameters, and then
call ISteamGameServer::LogOnAnonymous() or ISteamGameServer::LogOn()

- unIP will usually be zero.  If you are on a machine with multiple IP addresses, you can pass a non-zero
value here and the relevant sockets will be bound to that IP.  This can be used to ensure that
the IP you desire is the one used in the server browser.
- usGamePort is the port that clients will connect to for gameplay.  You will usually open up your
own socket bound to this port.
- usQueryPort is the port that will manage server browser related duties and info
pings from clients.  If you pass STEAMGAMESERVER_QUERY_PORT_SHARED for usQueryPort, then it
will use "GameSocketShare" mode, which means that the game is responsible for sending and receiving
UDP packets for the master  server updater.  (See ISteamGameServer::HandleIncomingPacket and
ISteamGameServer::GetNextOutgoingPacket.)
- The version string should be in the form x.x.x.x, and is used by the master server to detect when the
server is out of date.  (Only servers with the latest version will be listed.)

On success k_ESteamAPIInitResult_OK is returned.  Otherwise, if pOutErrMsg is non-NULL,
it will receive a non-localized message that explains the reason for the failure
```

<a id="sym-1940878"></a>

## SteamGameServer_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 58 · function

```
bool SteamGameServer_Init(uint32 unIP,uint16 usGamePort,uint16 usQueryPort,EServerMode eServerMode,const char * pchVersionString)
```

AST · строки 58–61

```
60 Возвращает SteamGameServer_InitEx( unIP, usGamePort, usQueryPort, eServerMode, pchVersionString, NULL ) == k_ESteamAPIInitResult_OK
```

<a id="sym-1940879"></a>

## SteamGameServer_Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 64 · prototype

```
S_API void SteamGameServer_Shutdown()
```

Комментарий исходника

```
Shutdown SteamGameSeverXxx interfaces, log out, and free resources.
```

<a id="sym-1940880"></a>

## SteamGameServer_ReleaseCurrentThreadMemory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 71 · prototype

```
void SteamGameServer_ReleaseCurrentThreadMemory()
```

[Разбор связанной реализации](symbols-1941.md#sym-1940885)

Комментарий исходника

```
Most Steam API functions allocate some amount of thread-local memory for
parameter storage. Calling SteamGameServer_ReleaseCurrentThreadMemory()
will free all API-related memory associated with the calling thread.
This memory is released automatically by SteamGameServer_RunCallbacks(),
so single-threaded servers do not need to explicitly call this function.
```

<a id="sym-1940881"></a>

## SteamGameServer_BSecure

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 73 · prototype

```
S_API bool SteamGameServer_BSecure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1940882"></a>

## SteamGameServer_GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 74 · prototype

```
S_API uint64 SteamGameServer_GetSteamID()
```

Реализация для этой записи пока не установлена.

<a id="sym-1940883"></a>

## SteamInternal_GameServer_Init_V2

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 91 · prototype

```
S_API ESteamAPIInitResult S_CALLTYPE SteamInternal_GameServer_Init_V2(uint32 unIP,uint16 usGamePort,uint16 usQueryPort,EServerMode eServerMode,const char * pchVersionString,const char * pszInternalCheckInterfaceVersions,SteamErrMsg * pOutErrMsg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 107](symbols-1941.md#sym-1940884)

<a id="sym-1940884"></a>

## SteamGameServer_InitEx

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 92 · function

```
ESteamAPIInitResult SteamGameServer_InitEx(uint32 unIP,uint16 usGamePort,uint16 usQueryPort,EServerMode eServerMode,const char * pchVersionString,SteamErrMsg * pOutErrMsg)
```

AST · строки 92–108

```
94 Объявляет — const char *pszInternalCheckInterfaceVersions = STEAMUTILS_INTERFACE_VERSION "\0" STEAMNETWORKINGUTILS_INTERFACE_VERSION "\0" STEAMGAMESERVER_INTERFACE_VERSION "\0" STEAMGAMESERVERSTATS_INTERFACE_VERSION "\0" STEAMHTTP_INTERFACE_VERSION "\0" STEAMINVENTORY_INTERFACE_VERSION "\0" STEAMNETWORKING_INTERFACE_VERSION "\0" STEAMNETWORKINGMESSAGES_INTERFACE_VERSION "\0" STEAMNETWORKINGSOCKETS_INTERFACE_VERSION "\0" STEAMUGC_INTERFACE_VERSION "\0" "\0";
107 Возвращает SteamInternal_GameServer_Init_V2( unIP, usGamePort, usQueryPort, eServerMode, pchVersionString, pszInternalCheckInterfaceVersions, pOutErrMsg )
```

<a id="sym-1940885"></a>

## SteamGameServer_ReleaseCurrentThreadMemory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_gameserver.h, строка 109 · function

```
void SteamGameServer_ReleaseCurrentThreadMemory()
```

Передаёт управление SteamAPI_ReleaseCurrentThreadMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает SteamAPI_ReleaseCurrentThreadMemory()
```

<a id="sym-1940886"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 491 · function

```
CSteamID::CSteamID()
```

AST · строки 491–497

```
493 Записывает в m_steamid.m_comp.m_unAccountID значение 0
494 Записывает в m_steamid.m_comp.m_EAccountType значение k_EAccountTypeInvalid
495 Записывает в m_steamid.m_comp.m_EUniverse значение k_EUniverseInvalid
496 Записывает в m_steamid.m_comp.m_unAccountInstance значение 0
```

<a id="sym-1940887"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 506 · function

```
CSteamID::CSteamID(uint32 unAccountID,EUniverse eUniverse,EAccountType eAccountType)
```

Передаёт управление Set с аргументами  unAccountID, eUniverse, eAccountType . Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает Set( unAccountID, eUniverse, eAccountType )
```

<a id="sym-1940888"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 519 · function

```
CSteamID::CSteamID(uint32 unAccountID,unsigned int unAccountInstance,EUniverse eUniverse,EAccountType eAccountType)
```

AST · строки 519–525

```
521 Ветка препроцессора — #if defined(_SERVER) && defined(Assert)
522   Вызывает Assert( ( k_EAccountTypeIndividual != eAccountType ) || ( unAccountInstance == k_unSteamUserDefaultInstance ) )
524 Вызывает InstancedSet( unAccountID, unAccountInstance, eUniverse, eAccountType )
```

<a id="sym-1940889"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 534 · function

```
CSteamID::CSteamID(uint64 ulSteamID)
```

Передаёт управление SetFromUint64 с аргументами  ulSteamID . Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает SetFromUint64( ulSteamID )
```

<a id="sym-1940890"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 539 · function

```
CSteamID::CSteamID(uint64_t ulSteamID)
```

AST · строки 539–542

```
541 Вызывает SetFromUint64( (uint64)ulSteamID )
```

<a id="sym-1940891"></a>

## CSteamID::Set

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 552 · function

```
void CSteamID::Set(uint32 unAccountID,EUniverse eUniverse,EAccountType eAccountType)
```

AST · строки 552–566

```
554 Записывает в m_steamid.m_comp.m_unAccountID значение unAccountID
555 Записывает в m_steamid.m_comp.m_EUniverse значение eUniverse
556 Записывает в m_steamid.m_comp.m_EAccountType значение eAccountType
558 Если ( eAccountType == k_EAccountTypeClan || eAccountType == k_EAccountTypeGameServer )
560   Записывает в m_steamid.m_comp.m_unAccountInstance значение 0
562 Иначе
564   Записывает в m_steamid.m_comp.m_unAccountInstance значение k_unSteamUserDefaultInstance
```

<a id="sym-1940892"></a>

## CSteamID::InstancedSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 575 · function

```
void CSteamID::InstancedSet(uint32 unAccountID,uint32 unInstance,EUniverse eUniverse,EAccountType eAccountType)
```

AST · строки 575–581

```
577 Записывает в m_steamid.m_comp.m_unAccountID значение unAccountID
578 Записывает в m_steamid.m_comp.m_EUniverse значение eUniverse
579 Записывает в m_steamid.m_comp.m_EAccountType значение eAccountType
580 Записывает в m_steamid.m_comp.m_unAccountInstance значение unInstance
```

<a id="sym-1940893"></a>

## CSteamID::FullSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 588 · function

```
void CSteamID::FullSet(uint64 ulIdentifier,EUniverse eUniverse,EAccountType eAccountType)
```

AST · строки 588–594

```
590 Записывает в m_steamid.m_comp.m_unAccountID значение ( ulIdentifier & k_unSteamAccountIDMask )
591 Записывает в m_steamid.m_comp.m_unAccountInstance значение ( ( ulIdentifier >> 32 ) & k_unSteamAccountInstanceMask )
592 Записывает в m_steamid.m_comp.m_EUniverse значение eUniverse
593 Записывает в m_steamid.m_comp.m_EAccountType значение eAccountType
```

<a id="sym-1940894"></a>

## CSteamID::SetFromUint64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 601 · function

```
void CSteamID::SetFromUint64(uint64 ulSteamID)
```

Выполняет присваивание m_steamid.m_unAll64Bits из ulSteamID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 601–604

```
603 Записывает в m_steamid.m_unAll64Bits значение ulSteamID
```

<a id="sym-1940895"></a>

## CSteamID::Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 610 · function

```
void CSteamID::Clear()
```

AST · строки 610–616

```
612 Записывает в m_steamid.m_comp.m_unAccountID значение 0
613 Записывает в m_steamid.m_comp.m_EAccountType значение k_EAccountTypeInvalid
614 Записывает в m_steamid.m_comp.m_EUniverse значение k_EUniverseInvalid
615 Записывает в m_steamid.m_comp.m_unAccountInstance значение 0
```

<a id="sym-1940896"></a>

## CSteamID::ConvertToUint64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 622 · function

```
uint64 CSteamID::ConvertToUint64() const
```

AST · строки 622–625

```
624 Возвращает m_steamid.m_unAll64Bits
```

<a id="sym-1940897"></a>

## CSteamID::GetStaticAccountKey

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 635 · function

```
uint64 CSteamID::GetStaticAccountKey() const
```

AST · строки 635–639

```
638 Возвращает (uint64) ( ( ( (uint64) m_steamid.m_comp.m_EUniverse ) << 56 ) + ((uint64) m_steamid.m_comp.m_EAccountType << 52 ) + m_steamid.m_comp.m_unAccountID )
```

<a id="sym-1940898"></a>

## CSteamID::CreateBlankAnonLogon

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 645 · function

```
void CSteamID::CreateBlankAnonLogon(EUniverse eUniverse)
```

AST · строки 645–651

```
647 Записывает в m_steamid.m_comp.m_unAccountID значение 0
648 Записывает в m_steamid.m_comp.m_EAccountType значение k_EAccountTypeAnonGameServer
649 Записывает в m_steamid.m_comp.m_EUniverse значение eUniverse
650 Записывает в m_steamid.m_comp.m_unAccountInstance значение 0
```

<a id="sym-1940899"></a>

## CSteamID::CreateBlankAnonUserLogon

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 657 · function

```
void CSteamID::CreateBlankAnonUserLogon(EUniverse eUniverse)
```

AST · строки 657–663

```
659 Записывает в m_steamid.m_comp.m_unAccountID значение 0
660 Записывает в m_steamid.m_comp.m_EAccountType значение k_EAccountTypeAnonUser
661 Записывает в m_steamid.m_comp.m_EUniverse значение eUniverse
662 Записывает в m_steamid.m_comp.m_unAccountInstance значение 0
```

<a id="sym-1940900"></a>

## CSteamID::BBlankAnonAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 668 · function

```
bool CSteamID::BBlankAnonAccount() const
```

AST · строки 668–671

```
670 Возвращает m_steamid.m_comp.m_unAccountID == 0 && BAnonAccount() && m_steamid.m_comp.m_unAccountInstance == 0
```

<a id="sym-1940901"></a>

## CSteamID::BGameServerAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 676 · function

```
bool CSteamID::BGameServerAccount() const
```

AST · строки 676–679

```
678 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeGameServer || m_steamid.m_comp.m_EAccountType == k_EAccountTypeAnonGameServer
```

<a id="sym-1940902"></a>

## CSteamID::BPersistentGameServerAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 684 · function

```
bool CSteamID::BPersistentGameServerAccount() const
```

Результат определяет оператор == для левого операнда m_steamid.m_comp.m_EAccountType и правого операнда k_EAccountTypeGameServer.

AST · строки 684–687

```
686 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeGameServer
```

<a id="sym-1940903"></a>

## CSteamID::BAnonGameServerAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 692 · function

```
bool CSteamID::BAnonGameServerAccount() const
```

Результат определяет оператор == для левого операнда m_steamid.m_comp.m_EAccountType и правого операнда k_EAccountTypeAnonGameServer.

AST · строки 692–695

```
694 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeAnonGameServer
```

<a id="sym-1940904"></a>

## CSteamID::BContentServerAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 700 · function

```
bool CSteamID::BContentServerAccount() const
```

Результат определяет оператор == для левого операнда m_steamid.m_comp.m_EAccountType и правого операнда k_EAccountTypeContentServer.

AST · строки 700–703

```
702 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeContentServer
```

<a id="sym-1940905"></a>

## CSteamID::BClanAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 709 · function

```
bool CSteamID::BClanAccount() const
```

Результат определяет оператор == для левого операнда m_steamid.m_comp.m_EAccountType и правого операнда k_EAccountTypeClan.

AST · строки 709–712

```
711 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeClan
```

<a id="sym-1940906"></a>

## CSteamID::BChatAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 718 · function

```
bool CSteamID::BChatAccount() const
```

Результат определяет оператор == для левого операнда m_steamid.m_comp.m_EAccountType и правого операнда k_EAccountTypeChat.

AST · строки 718–721

```
720 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeChat
```

<a id="sym-1940907"></a>

## CSteamID::IsLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 726 · function

```
bool CSteamID::IsLobby() const
```

AST · строки 726–730

```
728 Возвращает ( m_steamid.m_comp.m_EAccountType == k_EAccountTypeChat ) && ( m_steamid.m_comp.m_unAccountInstance & k_EChatInstanceFlagLobby )
```

<a id="sym-1940908"></a>

## CSteamID::BIndividualAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 736 · function

```
bool CSteamID::BIndividualAccount() const
```

AST · строки 736–739

```
738 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeIndividual || m_steamid.m_comp.m_EAccountType == k_EAccountTypeConsoleUser
```

<a id="sym-1940909"></a>

## CSteamID::BAnonAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 745 · function

```
bool CSteamID::BAnonAccount() const
```

AST · строки 745–748

```
747 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeAnonUser || m_steamid.m_comp.m_EAccountType == k_EAccountTypeAnonGameServer
```

<a id="sym-1940910"></a>

## CSteamID::BAnonUserAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 753 · function

```
bool CSteamID::BAnonUserAccount() const
```

Результат определяет оператор == для левого операнда m_steamid.m_comp.m_EAccountType и правого операнда k_EAccountTypeAnonUser.

AST · строки 753–756

```
755 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeAnonUser
```

<a id="sym-1940911"></a>

## CSteamID::BConsoleUserAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 761 · function

```
bool CSteamID::BConsoleUserAccount() const
```

Результат определяет оператор == для левого операнда m_steamid.m_comp.m_EAccountType и правого операнда k_EAccountTypeConsoleUser.

AST · строки 761–764

```
763 Возвращает m_steamid.m_comp.m_EAccountType == k_EAccountTypeConsoleUser
```

<a id="sym-1940912"></a>

## CSteamID::SetAccountID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 767 · function

```
void CSteamID::SetAccountID(uint32 unAccountID)
```

Выполняет присваивание m_steamid.m_comp.m_unAccountID из unAccountID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 767–767

```
767 Записывает в m_steamid.m_comp.m_unAccountID значение unAccountID
```

<a id="sym-1940913"></a>

## CSteamID::SetAccountInstance

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 768 · function

```
void CSteamID::SetAccountInstance(uint32 unInstance)
```

Выполняет присваивание m_steamid.m_comp.m_unAccountInstance из unInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 768–768

```
768 Записывает в m_steamid.m_comp.m_unAccountInstance значение unInstance
```

<a id="sym-1940914"></a>

## CSteamID::GetAccountID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 770 · function

```
AccountID_t CSteamID::GetAccountID() const
```

AST · строки 770–770

```
770 Возвращает m_steamid.m_comp.m_unAccountID
```

<a id="sym-1940915"></a>

## CSteamID::GetUnAccountInstance

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 771 · function

```
uint32 CSteamID::GetUnAccountInstance() const
```

AST · строки 771–771

```
771 Возвращает m_steamid.m_comp.m_unAccountInstance
```

<a id="sym-1940916"></a>

## CSteamID::GetEAccountType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 772 · function

```
EAccountType CSteamID::GetEAccountType() const
```

AST · строки 772–772

```
772 Возвращает ( EAccountType ) m_steamid.m_comp.m_EAccountType
```

<a id="sym-1940917"></a>

## CSteamID::GetEUniverse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 773 · function

```
EUniverse CSteamID::GetEUniverse() const
```

AST · строки 773–773

```
773 Возвращает m_steamid.m_comp.m_EUniverse
```

<a id="sym-1940918"></a>

## CSteamID::SetEUniverse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 774 · function

```
void CSteamID::SetEUniverse(EUniverse eUniverse)
```

Выполняет присваивание m_steamid.m_comp.m_EUniverse из eUniverse. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 774–774

```
774 Записывает в m_steamid.m_comp.m_EUniverse значение eUniverse
```

<a id="sym-1940919"></a>

## CSteamID::IsValid

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 775 · prototype

```
bool CSteamID::IsValid() const
```

[Разбор связанной реализации](symbols-1941.md#sym-1940932)

<a id="sym-1940920"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 778 · prototype

```
CSteamID::CSteamID(const char * pchSteamID,EUniverse eDefaultUniverse=k_EUniverseInvalid)
```

Комментарий исходника

```
this set of functions is hidden, will be moved out of class
```

<a id="sym-1940921"></a>

## CSteamID::Render

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 779 · prototype

```
const char * CSteamID::Render() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1940922"></a>

## CSteamID::Render

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 780 · prototype

```
const char * CSteamID::Render(uint64 ulSteamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940923"></a>

## CSteamID::SetFromString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 782 · prototype

```
void CSteamID::SetFromString(const char * pchSteamID,EUniverse eDefaultUniverse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940924"></a>

## CSteamID::SetFromStringStrict

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 788 · prototype

```
bool CSteamID::SetFromStringStrict(const char * pchSteamID,EUniverse eDefaultUniverse)
```

Комментарий исходника

```
SetFromString allows many partially-correct strings, constraining how
we might be able to change things in the future.
SetFromStringStrict requires the exact string forms that we support
and is preferred when the caller knows it's safe to be strict.
Returns whether the string parsed correctly.
```

<a id="sym-1940925"></a>

## CSteamID::operator ==

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 790 · function

```
bool CSteamID::operator ==(const CSteamID & val) const
```

Результат определяет оператор == для левого операнда m_steamid.m_unAll64Bits и правого операнда val.m_steamid.m_unAll64Bits.

AST · строки 790–790

```
790 Возвращает m_steamid.m_unAll64Bits == val.m_steamid.m_unAll64Bits
```

<a id="sym-1940926"></a>

## CSteamID::operator !=

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 791 · function

```
bool CSteamID::operator !=(const CSteamID & val) const
```

AST · строки 791–791

```
791 Возвращает !operator==( val )
```

<a id="sym-1940927"></a>

## CSteamID::operator <

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 792 · function

```
bool CSteamID::operator <(const CSteamID & val) const
```

Результат определяет оператор < для левого операнда m_steamid.m_unAll64Bits и правого операнда val.m_steamid.m_unAll64Bits.

AST · строки 792–792

```
792 Возвращает m_steamid.m_unAll64Bits < val.m_steamid.m_unAll64Bits
```

<a id="sym-1940928"></a>

## CSteamID::operator >

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 793 · function

```
bool CSteamID::operator >(const CSteamID & val) const
```

Результат определяет оператор > для левого операнда m_steamid.m_unAll64Bits и правого операнда val.m_steamid.m_unAll64Bits.

AST · строки 793–793

```
793 Возвращает m_steamid.m_unAll64Bits > val.m_steamid.m_unAll64Bits
```

<a id="sym-1940929"></a>

## CSteamID::BValidExternalSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 796 · prototype

```
bool CSteamID::BValidExternalSteamID() const
```

Комментарий исходника

```
DEBUG function
```

<a id="sym-1940930"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 803 · prototype

```
CSteamID::CSteamID(uint32)
```

Комментарий исходника

```
These are defined here to prevent accidental implicit conversion of a u32AccountID to a CSteamID.
If you get a compiler error about an ambiguous constructor/function then it may be because you're
passing a 32-bit int to a function that takes a CSteamID. You should explicitly create the SteamID
using the correct Universe and account Type/Instance values.
```

<a id="sym-1940931"></a>

## CSteamID::CSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 804 · prototype

```
CSteamID::CSteamID(int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940932"></a>

## CSteamID::IsValid

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 828 · function

```
bool CSteamID::IsValid() const
```

AST · строки 828–855

```
830 Если ( m_steamid.m_comp.m_EAccountType <= k_EAccountTypeInvalid || m_steamid.m_comp.m_EAccountType >= k_EAccountTypeMax )
831   Возвращает false
833 Если ( m_steamid.m_comp.m_EUniverse <= k_EUniverseInvalid || m_steamid.m_comp.m_EUniverse >= k_EUniverseMax )
834   Возвращает false
836 Если ( m_steamid.m_comp.m_EAccountType == k_EAccountTypeIndividual )
838   Если ( m_steamid.m_comp.m_unAccountID == 0 || m_steamid.m_comp.m_unAccountInstance != k_unSteamUserDefaultInstance )
839     Возвращает false
842 Если ( m_steamid.m_comp.m_EAccountType == k_EAccountTypeClan )
844   Если ( m_steamid.m_comp.m_unAccountID == 0 || m_steamid.m_comp.m_unAccountInstance != 0 )
845     Возвращает false
848 Если ( m_steamid.m_comp.m_EAccountType == k_EAccountTypeGameServer )
850   Если ( m_steamid.m_comp.m_unAccountID == 0 )
851     Возвращает false
854 Возвращает true
```

<a id="sym-1940933"></a>

## SteamIDFromSteam2UserID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 864 · function

```
CSteamID SteamIDFromSteam2UserID(TSteamGlobalUserID * pTSteamGlobalUserID,EUniverse eUniverse)
```

AST · строки 864–870

```
866 Объявляет — uint32 unAccountID = pTSteamGlobalUserID->m_SteamLocalUserID.Split.Low32bits * 2 + pTSteamGlobalUserID->m_SteamLocalUserID.Split.High32bits;
869 Возвращает CSteamID( unAccountID, k_unSteamUserDefaultInstance, eUniverse, k_EAccountTypeIndividual )
```

<a id="sym-1940934"></a>

## SteamIDFromSteam2String

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 872 · prototype

```
bool SteamIDFromSteam2String(const char * pchSteam2ID,EUniverse eUniverse,CSteamID * pSteamIDOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940935"></a>

## SteamIDToSteam2UserID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 878 · function

```
TSteamGlobalUserID SteamIDToSteam2UserID(CSteamID steamID)
```

AST · строки 878–887

```
880 Объявляет — TSteamGlobalUserID steamGlobalUserID;
882 Записывает в steamGlobalUserID.m_SteamInstanceID значение 0
883 Записывает в steamGlobalUserID.m_SteamLocalUserID.Split.High32bits значение steamID.GetAccountID() % 2
884 Записывает в steamGlobalUserID.m_SteamLocalUserID.Split.Low32bits значение steamID.GetAccountID() / 2
886 Возвращает steamGlobalUserID
```

<a id="sym-1940936"></a>

## ChatIDFromSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 911 · prototype

```
CSteamID ChatIDFromSteamID(const CSteamID & steamID)
```

Комментарий исходника

```
Returns the matching chat steamID, with the default instance of 0
If the steamID passed in is already of type k_EAccountTypeChat it will be returned with the same instance
```

<a id="sym-1940937"></a>

## ClanIDFromSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 914 · prototype

```
CSteamID ClanIDFromSteamID(const CSteamID & steamID)
```

Комментарий исходника

```
Returns the matching clan steamID, with the default instance of 0
If the steamID passed in is already of type k_EAccountTypeClan it will be returned with the same instance
```

<a id="sym-1940938"></a>

## ChatIDFromClanID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 916 · prototype

```
CSteamID ChatIDFromClanID(const CSteamID & steamIDClan)
```

Комментарий исходника

```
Asserts steamID type before conversion
```

<a id="sym-1940939"></a>

## ClanIDFromChatID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 918 · prototype

```
CSteamID ClanIDFromChatID(const CSteamID & steamIDChat)
```

Комментарий исходника

```
Asserts steamID type before conversion
```

<a id="sym-1940940"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 938 · function

```
CGameID::CGameID()
```

AST · строки 938–943

```
940 Записывает в m_gameID.m_nType значение k_EGameIDTypeApp
941 Записывает в m_gameID.m_nAppID значение k_uAppIdInvalid
942 Записывает в m_gameID.m_nModID значение 0
```

<a id="sym-1940941"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 945 · function

```
CGameID::CGameID(uint64 ulGameID)
```

Выполняет присваивание m_ulGameID из ulGameID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 945–948

```
947 Записывает в m_ulGameID значение ulGameID
```

<a id="sym-1940942"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 950 · function

```
CGameID::CGameID(uint64_t ulGameID)
```

AST · строки 950–953

```
952 Записывает в m_ulGameID значение (uint64)ulGameID
```

<a id="sym-1940943"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 956 · function

```
CGameID::CGameID(int32 nAppID)
```

AST · строки 956–960

```
958 Записывает в m_ulGameID значение 0
959 Записывает в m_gameID.m_nAppID значение nAppID
```

<a id="sym-1940944"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 962 · function

```
CGameID::CGameID(uint32 nAppID)
```

AST · строки 962–966

```
964 Записывает в m_ulGameID значение 0
965 Записывает в m_gameID.m_nAppID значение nAppID
```

<a id="sym-1940945"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 969 · function

```
CGameID::CGameID(uint32 nAppID,uint32 nModID,CGameID::EGameIDType nType)
```

AST · строки 969–974

```
971 Записывает в m_gameID.m_nAppID значение nAppID
972 Записывает в m_gameID.m_nModID значение nModID
973 Записывает в m_gameID.m_nType значение nType
```

<a id="sym-1940946"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 976 · function

```
CGameID::CGameID(const CGameID & that)
```

Выполняет присваивание m_ulGameID из that.m_ulGameID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 976–979

```
978 Записывает в m_ulGameID значение that.m_ulGameID
```

<a id="sym-1940947"></a>

## CGameID::operator =

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 981 · function

```
CGameID & CGameID::operator =(const CGameID & that)
```

Границы Ctags · строки 981–985

```
983 Записывает в m_ulGameID значение that.m_ulGameID
984 Возвращает *this
```

<a id="sym-1940948"></a>

## CGameID::CGameID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 988 · prototype

```
CGameID::CGameID(const char * pchGameID)
```

Комментарий исходника

```
Hidden functions used only by Steam
```

<a id="sym-1940949"></a>

## CGameID::Render

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 989 · prototype

```
const char * CGameID::Render() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1940950"></a>

## CGameID::Render

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 990 · prototype

```
const char * CGameID::Render(uint64 ulGameID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940951"></a>

## CGameID::ToUint64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 992 · function

```
uint64 CGameID::ToUint64() const
```

AST · строки 992–995

```
994 Возвращает m_ulGameID
```

<a id="sym-1940952"></a>

## CGameID::GetUint64Ptr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 997 · function

```
uint64 * CGameID::GetUint64Ptr()
```

Применяет унарный оператор & к m_ulGameID и возвращает результат.

AST · строки 997–1000

```
999 Возвращает &m_ulGameID
```

<a id="sym-1940953"></a>

## CGameID::Set

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1002 · function

```
void CGameID::Set(uint64 ulGameID)
```

Выполняет присваивание m_ulGameID из ulGameID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1002–1005

```
1004 Записывает в m_ulGameID значение ulGameID
```

<a id="sym-1940954"></a>

## CGameID::IsMod

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1007 · function

```
bool CGameID::IsMod() const
```

AST · строки 1007–1010

```
1009 Возвращает ( m_gameID.m_nType == k_EGameIDTypeGameMod )
```

<a id="sym-1940955"></a>

## CGameID::IsShortcut

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1012 · function

```
bool CGameID::IsShortcut() const
```

AST · строки 1012–1015

```
1014 Возвращает ( m_gameID.m_nType == k_EGameIDTypeShortcut )
```

<a id="sym-1940956"></a>

## CGameID::IsP2PFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1017 · function

```
bool CGameID::IsP2PFile() const
```

AST · строки 1017–1020

```
1019 Возвращает ( m_gameID.m_nType == k_EGameIDTypeP2P )
```

<a id="sym-1940957"></a>

## CGameID::IsSteamApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1022 · function

```
bool CGameID::IsSteamApp() const
```

AST · строки 1022–1025

```
1024 Возвращает ( m_gameID.m_nType == k_EGameIDTypeApp )
```

<a id="sym-1940958"></a>

## CGameID::ModID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1027 · function

```
uint32 CGameID::ModID() const
```

AST · строки 1027–1030

```
1029 Возвращает m_gameID.m_nModID
```

<a id="sym-1940959"></a>

## CGameID::AppID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1033 · function

```
uint32 CGameID::AppID(bool=false) const
```

AST · строки 1033–1036

```
1035 Возвращает m_gameID.m_nAppID
```

<a id="sym-1940960"></a>

## CGameID::AppID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1038 · prototype

```
uint32 CGameID::AppID(bool bShortcutOK=false) const
```

[Разбор связанной реализации](symbols-1941.md#sym-1940959)

<a id="sym-1940961"></a>

## CGameID::operator ==

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1041 · function

```
bool CGameID::operator ==(const CGameID & rhs) const
```

Результат определяет оператор == для левого операнда m_ulGameID и правого операнда rhs.m_ulGameID.

AST · строки 1041–1044

```
1043 Возвращает m_ulGameID == rhs.m_ulGameID
```

<a id="sym-1940962"></a>

## CGameID::operator !=

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1046 · function

```
bool CGameID::operator !=(const CGameID & rhs) const
```

AST · строки 1046–1049

```
1048 Возвращает !(*this == rhs)
```

<a id="sym-1940963"></a>

## CGameID::operator <

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1051 · function

```
bool CGameID::operator <(const CGameID & rhs) const
```

AST · строки 1051–1054

```
1053 Возвращает ( m_ulGameID < rhs.m_ulGameID )
```

<a id="sym-1940964"></a>

## CGameID::IsValid

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1056 · function

```
bool CGameID::IsValid() const
```

AST · строки 1056–1079

```
1059 Выбор ветви — switch( m_gameID.m_nType )
1061   Ветка k_EGameIDTypeApp
1062     Возвращает m_gameID.m_nAppID != k_uAppIdInvalid
1064   Ветка k_EGameIDTypeGameMod
1065     Возвращает m_gameID.m_nAppID != k_uAppIdInvalid && (m_gameID.m_nModID & 0x80000000)
1067   Ветка k_EGameIDTypeShortcut
1068     Возвращает m_gameID.m_nAppID == k_uAppIdInvalid && (m_gameID.m_nModID & 0x80000000) && m_gameID.m_nModID >= (5000 | 0x80000000)
1072   Ветка k_EGameIDTypeP2P
1073     Возвращает m_gameID.m_nAppID == k_uAppIdInvalid && (m_gameID.m_nModID & 0x80000000)
1075   Ветка default
1076     Возвращает false
```

<a id="sym-1940965"></a>

## CGameID::Reset

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamclientpublic.h, строка 1081 · function

```
void CGameID::Reset()
```

Выполняет присваивание m_ulGameID из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1081–1084

```
1083 Записывает в m_ulGameID значение 0
```

<a id="sym-1940966"></a>

## SteamEncryptedAppTicket_BDecryptTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 16 · prototype

```
S_API bool SteamEncryptedAppTicket_BDecryptTicket(const uint8 * rgubTicketEncrypted,uint32 cubTicketEncrypted,uint8 * rgubTicketDecrypted,uint32 * pcubTicketDecrypted,const uint8 rgubKey[k_nSteamEncryptedAppTicketSymmetricKeyLen],int cubKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940967"></a>

## SteamEncryptedAppTicket_BIsTicketForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 20 · prototype

```
S_API bool SteamEncryptedAppTicket_BIsTicketForApp(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940968"></a>

## SteamEncryptedAppTicket_GetTicketIssueTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 22 · prototype

```
S_API RTime32 SteamEncryptedAppTicket_GetTicketIssueTime(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940969"></a>

## SteamEncryptedAppTicket_GetTicketSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 24 · prototype

```
S_API void SteamEncryptedAppTicket_GetTicketSteamID(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted,CSteamID * psteamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940970"></a>

## SteamEncryptedAppTicket_GetTicketAppID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 26 · prototype

```
S_API AppId_t SteamEncryptedAppTicket_GetTicketAppID(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940971"></a>

## SteamEncryptedAppTicket_BUserOwnsAppInTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 28 · prototype

```
S_API bool SteamEncryptedAppTicket_BUserOwnsAppInTicket(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted,AppId_t nAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940972"></a>

## SteamEncryptedAppTicket_BUserIsVacBanned

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 30 · prototype

```
S_API bool SteamEncryptedAppTicket_BUserIsVacBanned(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940973"></a>

## SteamEncryptedAppTicket_BGetAppDefinedValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 32 · prototype

```
S_API bool SteamEncryptedAppTicket_BGetAppDefinedValue(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted,uint32 * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940974"></a>

## SteamEncryptedAppTicket_GetUserVariableData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 34 · prototype

```
S_API const uint8 * SteamEncryptedAppTicket_GetUserVariableData(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted,uint32 * pcubUserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940975"></a>

## SteamEncryptedAppTicket_BIsTicketSigned

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 36 · prototype

```
S_API bool SteamEncryptedAppTicket_BIsTicketSigned(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted,const uint8 * pubRSAKey,uint32 cubRSAKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940976"></a>

## SteamEncryptedAppTicket_BIsLicenseBorrowed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 38 · prototype

```
S_API bool SteamEncryptedAppTicket_BIsLicenseBorrowed(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940977"></a>

## SteamEncryptedAppTicket_BIsLicenseTemporary

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamencryptedappticket.h, строка 40 · prototype

```
S_API bool SteamEncryptedAppTicket_BIsLicenseTemporary(uint8 * rgubTicketDecrypted,uint32 cubTicketDecrypted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1940978"></a>

## BIsHTTPStatusSuccess

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamhttpenums.h, строка 114 · function

```
bool BIsHTTPStatusSuccess(EHTTPStatusCode eStatus)
```

AST · строки 114–117

```
116 Возвращает eStatus >= 200 && eStatus <= 299
```

<a id="sym-1940979"></a>

## ISteamNetworkingFakeUDPPort::DestroyFakeUDPPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingfakeip.h, строка 36 · prototype

```
void ISteamNetworkingFakeUDPPort::DestroyFakeUDPPort()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1940980"></a>

## ISteamNetworkingFakeUDPPort::SendMessageToFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingfakeip.h, строка 59 · prototype

```
EResult ISteamNetworkingFakeUDPPort::SendMessageToFakeIP(const SteamNetworkingIPAddr & remoteAddress,const void * pData,uint32 cbData,int nSendFlags)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1940981"></a>

## ISteamNetworkingFakeUDPPort::ReceiveMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingfakeip.h, строка 67 · prototype

```
int ISteamNetworkingFakeUDPPort::ReceiveMessages(SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1940982"></a>

## ISteamNetworkingFakeUDPPort::ScheduleCleanup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingfakeip.h, строка 77 · prototype

```
void ISteamNetworkingFakeUDPPort::ScheduleCleanup(const SteamNetworkingIPAddr & remoteAddress)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1940983"></a>

## SteamNetworkingIPAddr::Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 200 · prototype

```
void SteamNetworkingIPAddr::Clear()
```

[Разбор связанной реализации](symbols-1942.md#sym-1941039)

<a id="sym-1940984"></a>

## SteamNetworkingIPAddr::IsIPv6AllZeros

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 201 · prototype

```
bool SteamNetworkingIPAddr::IsIPv6AllZeros() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941040)

<a id="sym-1940985"></a>

## SteamNetworkingIPAddr::SetIPv6

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 202 · prototype

```
void SteamNetworkingIPAddr::SetIPv6(const uint8 * ipv6,uint16 nPort)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941041)

<a id="sym-1940986"></a>

## SteamNetworkingIPAddr::SetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 203 · prototype

```
void SteamNetworkingIPAddr::SetIPv4(uint32 nIP,uint16 nPort)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941042)

<a id="sym-1940987"></a>

## SteamNetworkingIPAddr::IsIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 204 · prototype

```
bool SteamNetworkingIPAddr::IsIPv4() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941043)

<a id="sym-1940988"></a>

## SteamNetworkingIPAddr::GetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 205 · prototype

```
uint32 SteamNetworkingIPAddr::GetIPv4() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941044)

<a id="sym-1940989"></a>

## SteamNetworkingIPAddr::SetIPv6LocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 206 · prototype

```
void SteamNetworkingIPAddr::SetIPv6LocalHost(uint16 nPort=0)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941045)

<a id="sym-1940990"></a>

## SteamNetworkingIPAddr::IsLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 207 · prototype

```
bool SteamNetworkingIPAddr::IsLocalHost() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941046)

<a id="sym-1940991"></a>

## SteamNetworkingIPAddr::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 220 · prototype

```
void SteamNetworkingIPAddr::ToString(char * buf,size_t cbBuf,bool bWithPort) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1940.md#sym-1939359) · [вариант 2](symbols-1940.md#sym-1939364)

Комментарий исходника

```
Print to a string, with or without the port.  Mapped IPv4 addresses are printed
as dotted decimal (12.34.56.78), otherwise this will print the canonical
form according to RFC5952.  If you include the port, IPv6 will be surrounded by
brackets, e.g. [::1:2]:80.  Your buffer should be at least k_cchMaxString bytes
to avoid truncation

See also SteamNetworkingIdentityRender
```

<a id="sym-1940992"></a>

## SteamNetworkingIPAddr::ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 224 · prototype

```
bool SteamNetworkingIPAddr::ParseString(const char * pszStr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1940.md#sym-1939360) · [вариант 2](symbols-1940.md#sym-1939365)

Комментарий исходника

```
Parse an IP address and optional port.  If a port is not present, it is set to 0.
(This means that you cannot tell if a zero port was explicitly specified.)
```

<a id="sym-1940993"></a>

## SteamNetworkingIPAddr::operator ==

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 242 · prototype

```
bool SteamNetworkingIPAddr::operator ==(const SteamNetworkingIPAddr & x) const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941047)

Комментарий исходника

```
See if two addresses are identical
```

<a id="sym-1940994"></a>

## SteamNetworkingIPAddr::GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 246 · prototype

```
ESteamNetworkingFakeIPType SteamNetworkingIPAddr::GetFakeIPType() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1940.md#sym-1939361) · [вариант 2](symbols-1940.md#sym-1939366)

Комментарий исходника

```
Classify address as FakeIP.  This function never returns
k_ESteamNetworkingFakeIPType_Invalid.
```

<a id="sym-1940995"></a>

## SteamNetworkingIPAddr::IsFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 249 · function

```
bool SteamNetworkingIPAddr::IsFakeIP() const
```

AST · строки 249–249

```
249 Возвращает GetFakeIPType() > k_ESteamNetworkingFakeIPType_NotFake
```

<a id="sym-1940996"></a>

## SteamNetworkingIdentity::Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 266 · prototype

```
void SteamNetworkingIdentity::Clear()
```

[Разбор связанной реализации](symbols-1942.md#sym-1941048)

<a id="sym-1940997"></a>

## SteamNetworkingIdentity::IsInvalid

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 267 · prototype

```
bool SteamNetworkingIdentity::IsInvalid() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941049)

<a id="sym-1940998"></a>

## SteamNetworkingIdentity::SetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 269 · prototype

```
void SteamNetworkingIdentity::SetSteamID(CSteamID steamID)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941050)

<a id="sym-1940999"></a>

## SteamNetworkingIdentity::GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 270 · prototype

```
CSteamID SteamNetworkingIdentity::GetSteamID() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941051)

<a id="sym-1941000"></a>

## SteamNetworkingIdentity::SetSteamID64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 271 · prototype

```
void SteamNetworkingIdentity::SetSteamID64(uint64 steamID)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941052)

