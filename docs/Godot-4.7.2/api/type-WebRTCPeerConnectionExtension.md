# WebRTCPeerConnectionExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [WebRTCPeerConnection](type-WebRTCPeerConnection.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webrtc/doc_classes/WebRTCPeerConnectionExtension.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e40465254d0e19"></a>

### `_add_ice_candidate(sdp_mid_name: String, sdp_mline_index: int, sdp_name: String) → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `WebRTCPeerConnection.add_ice_candidate`. Контракт базового метода приведён ниже.

Добавьте кандидата ice, сгенерированного удаленным пиром (и полученного через сервер сигнализации). См. `ice_candidate_created`.

<a id="entry-41a22ca847635e"></a>

### `_close() → void`

Модификаторы `virtual required`

Обработчик операции `WebRTCPeerConnection.close`. Контракт базового метода приведён ниже.

Закройте одноранговое соединение и все каналы данных, связанные с ним.
**Примечание:** Вы не сможете повторно использовать этот объект для нового соединения, если не вызовете `initialize`.

<a id="entry-0df97ed37d498e"></a>

### `_create_data_channel(label: String, config: Dictionary) → WebRTCDataChannel`

Модификаторы `virtual required`

Обработчик операции `WebRTCPeerConnection.create_data_channel`. Контракт базового метода приведён ниже.

Возвращает новый [WebRTCDataChannel](type-WebRTCDataChannel.md) (или `null` при неудаче) с заданной `label` и опционально настроенным через словарь `options`. Этот метод может быть вызван только тогда, когда соединение находится в состоянии `STATE_NEW`.
Существует два способа создания рабочего канала данных: либо вызвать `create_data_channel` только на одном из одноранговых узлов и прослушивать `data_channel_received` на другом, либо вызвать `create_data_channel` на обоих одноранговых узлах с одинаковыми значениями и параметром `"negotiated"`, установленным на `true`. 
Допустимые `options`:


```
{
	"negotiated": true, # Если установлено значение true (по умолчанию отключено), это означает, что канал согласовывается вне диапазона. Также необходимо задать «id». «data_channel_received» не будет вызываться.
	"id": 1, # Если «negotiated» имеет значение true, это значение также должно быть установлено на одно и то же значение на обоих одноранговых узлах.

	# Можно указать только один из maxRetransmits и maxPacketLifeTime, но не оба. Они делают канал ненадежным (но также лучше в реальном времени).
	"maxRetransmits": 1, # Укажите максимальное количество попыток, которые одноранговый узел предпримет для повторной передачи пакетов, если они не подтверждены.
	"maxPacketLifeTime": 100, # Укажите максимальный промежуток времени до прекращения повторной передачи неподтвержденных пакетов (в миллисекундах).
	"ordered": true, # В ненадежном режиме (т. е. установлено либо «maxRetransmits», либо «maxPacketLifetime») «ordered» (по умолчанию true) указывает, следует ли принудительно применять упорядочивание пакетов.

	"protocol": "my-custom-protocol", # Пользовательская строка под-протокола для этого канала.
}
```


**Примечание:** Вы должны сохранить ссылку на каналы, созданные таким образом, иначе они будут закрыты.

<a id="entry-c99e6d2d7cc291"></a>

### `_create_offer() → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `WebRTCPeerConnection.create_offer`. Контракт базового метода приведён ниже.

Создает новое предложение SDP для запуска соединения WebRTC с удаленным пиром. Перед вызовом этого метода должен быть создан хотя бы один [WebRTCDataChannel](type-WebRTCDataChannel.md). 
Если эта функция возвращает `OK`, `session_description_created` будет вызван, когда сеанс будет готов к отправке.

<a id="entry-0865d7fca33272"></a>

### `_get_connection_state() → int`

Модификаторы `virtual required const`

Перечисление результата `WebRTCPeerConnection.ConnectionState`

Обработчик операции `WebRTCPeerConnection.get_connection_state`. Контракт базового метода приведён ниже.

Возвращает состояние соединения.

<a id="entry-a1c2a3a1ce347e"></a>

### `_get_gathering_state() → int`

Модификаторы `virtual required const`

Перечисление результата `WebRTCPeerConnection.GatheringState`

Обработчик операции `WebRTCPeerConnection.get_gathering_state`. Контракт базового метода приведён ниже.

Возвращает ICE `GatheringState` соединения. Это позволяет определить, например, когда сбор кандидатов ICE завершен.

<a id="entry-566cfb70136a2b"></a>

### `_get_signaling_state() → int`

Модификаторы `virtual required const`

Перечисление результата `WebRTCPeerConnection.SignalingState`

Обработчик операции `WebRTCPeerConnection.get_signaling_state`. Контракт базового метода приведён ниже.

Возвращает состояние сигнализации на локальном конце соединения при подключении или повторном подключении к другому одноранговому узлу.

<a id="entry-73df5034c10473"></a>

### `_initialize(config: Dictionary) → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `WebRTCPeerConnection.initialize`. Контракт базового метода приведён ниже.

Повторно инициализируйте это одноранговое соединение, закрыв все ранее активные соединения и вернувшись в состояние `STATE_NEW`. Для настройки однорангового соединения можно передать словарь параметров `configuration`. 
Допустимые параметры `configuration`:


```
{
	"iceServers": [
		{
			"urls": [ "stun:stun.example.com:3478" ], # Один или несколько STUN-серверов.
		},
		{
			"urls": [ "turn:turn.example.com:3478" ], # Один или несколько STUN-серверов.
			"username": "a_username", # Необязательное имя пользователя для сервера TURN.
			"credential": "a_password", # Необязательное имя пользователя для сервера TURN.
		}
	]
}
```

<a id="entry-b90093b14143fd"></a>

### `_poll() → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `WebRTCPeerConnection.poll`. Контракт базового метода приведён ниже.

Чаще вызывайте этот метод (например, в `Node._process` или `Node._physics_process`) для правильного приема сигналов.

<a id="entry-7c72357556265a"></a>

### `_set_local_description(type: String, sdp: String) → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `WebRTCPeerConnection.set_local_description`. Контракт базового метода приведён ниже.

Устанавливает описание SDP локального однорангового узла. Это должно быть вызвано в ответ на `session_description_created`.
После вызова этой функции одноранговый узел начнет выдавать `ice_candidate_created` (если только не будет возвращено `Error`, отличное от `OK`).

<a id="entry-a263414d0c1dec"></a>

### `_set_remote_description(type: String, sdp: String) → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `WebRTCPeerConnection.set_remote_description`. Контракт базового метода приведён ниже.

Устанавливает описание SDP удаленного пира. Это должно быть вызвано со значениями, сгенерированными удаленным пиром и полученными через сервер сигнализации.
Если `type` — `"offer"`, то пир выдаст `session_description_created` с соответствующим ответом.
Если `type` — `"answer"`, то пир начнет выдавать `ice_candidate_created`.

## Реализация в исходниках

- [modules/webrtc/webrtc_peer_connection_extension.cpp](../source/modules/642f3ad3dbcbfe.html)
- [modules/webrtc/webrtc_peer_connection_extension.h](../source/modules/4df8c350b6b8e8.html)
