# WebRTCPeerConnection

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webrtc/doc_classes/WebRTCPeerConnection.xml)

Интерфейс для однорангового пир соединения WebRTC.

Соединение WebRTC между локальным компьютером и удаленным узлом. Предоставляет интерфейс для подключения, поддержания и мониторинга соединения.
Настройка соединения WebRTC между двумя узлами может показаться непростой задачей, но её можно разбить на 3 основных шага:
- Узел, желающий инициировать соединение (далее `A`), создает предложение и отправляет его другому узлу (далее `B`).
- `B` получает предложение, генерирует ответ и отправляет его `A`.
- Затем `A` и `B` генерируют и обмениваются ICE-кандидатами друг с другом.
После этих шагов соединение должно быть установлено. Подробности см. в связанных руководствах.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [WebRTC documentation](../manual/tutorials/networking/webrtc.html)
- [High-level multiplayer](../manual/tutorials/networking/high_level_multiplayer.html)

## Методы

<a id="entry-535c21e43d99c7"></a>

### `add_ice_candidate(media: String, index: int, name: String) → int`

Перечисление результата `Error`

Добавьте кандидата ice, сгенерированного удаленным пиром (и полученного через сервер сигнализации). См. `ice_candidate_created`.

<a id="entry-fe80cff670de5a"></a>

### `close() → void`

Закройте одноранговое соединение и все каналы данных, связанные с ним.
**Примечание:** Вы не сможете повторно использовать этот объект для нового соединения, если не вызовете `initialize`.

<a id="entry-4098f5ced79c3c"></a>

### `create_data_channel(label: String, options: Dictionary = {}) → WebRTCDataChannel`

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

<a id="entry-acf3a240a8216e"></a>

### `create_offer() → int`

Перечисление результата `Error`

Создает новое предложение SDP для запуска соединения WebRTC с удаленным пиром. Перед вызовом этого метода должен быть создан хотя бы один [WebRTCDataChannel](type-WebRTCDataChannel.md). 
Если эта функция возвращает `OK`, `session_description_created` будет вызван, когда сеанс будет готов к отправке.

<a id="entry-06d8b082ab1532"></a>

### `get_connection_state() → int`

Модификаторы `const`

Перечисление результата `WebRTCPeerConnection.ConnectionState`

Возвращает состояние соединения.

<a id="entry-0dc60c47a26158"></a>

### `get_gathering_state() → int`

Модификаторы `const`

Перечисление результата `WebRTCPeerConnection.GatheringState`

Возвращает ICE `GatheringState` соединения. Это позволяет определить, например, когда сбор кандидатов ICE завершен.

<a id="entry-90b7883bbb599e"></a>

### `get_signaling_state() → int`

Модификаторы `const`

Перечисление результата `WebRTCPeerConnection.SignalingState`

Возвращает состояние сигнализации на локальном конце соединения при подключении или повторном подключении к другому одноранговому узлу.

<a id="entry-8a64cd4e9cfe43"></a>

### `initialize(configuration: Dictionary = {}) → int`

Перечисление результата `Error`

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

<a id="entry-edd935a3a18edf"></a>

### `poll() → int`

Перечисление результата `Error`

Чаще вызывайте этот метод (например, в `Node._process` или `Node._physics_process`) для правильного приема сигналов.

<a id="entry-bb04c1989b7935"></a>

### `set_default_extension(extension_class: StringName) → void`

[webrtc_peer_connection.cpp, строка 43](../source/modules/8ebcac4333c336.html#f0)

Модификаторы `static`

Устанавливает `extension_class` в качестве [WebRTCPeerConnectionExtension](type-WebRTCPeerConnectionExtension.md) по умолчанию, возвращаемого при создании нового [WebRTCPeerConnection](type-WebRTCPeerConnection.md).

<a id="entry-e191c627339a4f"></a>

### `set_local_description(type: String, sdp: String) → int`

Перечисление результата `Error`

Устанавливает описание SDP локального однорангового узла. Это должно быть вызвано в ответ на `session_description_created`.
После вызова этой функции одноранговый узел начнет выдавать `ice_candidate_created` (если только не будет возвращено `Error`, отличное от `OK`).

<a id="entry-63c11a5cde2eae"></a>

### `set_remote_description(type: String, sdp: String) → int`

Перечисление результата `Error`

Устанавливает описание SDP удаленного пира. Это должно быть вызвано со значениями, сгенерированными удаленным пиром и полученными через сервер сигнализации.
Если `type` — `"offer"`, то пир выдаст `session_description_created` с соответствующим ответом.
Если `type` — `"answer"`, то пир начнет выдавать `ice_candidate_created`.

## Сигналы

<a id="entry-a2e8299b29d392"></a>

### `data_channel_received(channel: WebRTCDataChannel)`

Выдается при получении нового внутриполосного канала, т. е. когда канал был создан с `negotiated: false` (по умолчанию).
Объект будет экземпляром [WebRTCDataChannel](type-WebRTCDataChannel.md). Вы должны сохранить ссылку на него, иначе он будет автоматически закрыт. См. `create_data_channel`.

<a id="entry-42e5064e697c39"></a>

### `ice_candidate_created(media: String, index: int, name: String)`

Выдается при создании нового кандидата ICE. Три параметра предназначены для передачи удаленному пиру через сигнальный сервер.

<a id="entry-bf822de3c529f8"></a>

### `session_description_created(type: String, sdp: String)`

Выдается после успешного вызова `create_offer` или `set_remote_description` (когда он генерирует ответ). Параметры должны быть переданы `set_local_description` на этом объекте и отправлены удаленному пиру через сервер сигнализации.

## Константы и перечисления

<a id="entry-8947b785e26dd2"></a>

### `STATE_NEW`

Значение `0` · Перечисление `ConnectionState`

Новое соединение , каналы передачи данных и предложение могут быть созданы в этом состоянии.

<a id="entry-685adae7bb1582"></a>

### `STATE_CONNECTING`

Значение `1` · Перечисление `ConnectionState`

Узел подключается, ICE выполняется, ни один из транспортов не дал сбоев.

<a id="entry-324fb6328111d3"></a>

### `STATE_CONNECTED`

Значение `2` · Перечисление `ConnectionState`

Узел подключен, все транспорты ICE подключены.

<a id="entry-807daa2c7e098a"></a>

### `STATE_DISCONNECTED`

Значение `3` · Перечисление `ConnectionState`

По крайней мере один транспорт ICE отключен.

<a id="entry-3d7c4388514604"></a>

### `STATE_FAILED`

Значение `4` · Перечисление `ConnectionState`

Один или несколько транспортов ICE вышли из строя.

<a id="entry-395c57b41f7150"></a>

### `STATE_CLOSED`

Значение `5` · Перечисление `ConnectionState`

Соединение с одноранговым узлом закрыто (например, после вызова `close`).

<a id="entry-abeec35115cc36"></a>

### `GATHERING_STATE_NEW`

Значение `0` · Перечисление `GatheringState`

Соединение между одноранговыми узлами было только что создано и еще не выполняло никаких сетевых операций.

<a id="entry-e2a335719a413f"></a>

### `GATHERING_STATE_GATHERING`

Значение `1` · Перечисление `GatheringState`

Агент ICE находится в процессе сбора кандидатов на подключение.

<a id="entry-5a2dcb144403a3"></a>

### `GATHERING_STATE_COMPLETE`

Значение `2` · Перечисление `GatheringState`

Агент ICE завершил сбор кандидатов. Если произойдет что-то, требующее сбора новых кандидатов, например, добавление нового интерфейса или добавление нового сервера ICE, состояние вернется к сбору, чтобы собрать этих кандидатов.

<a id="entry-c31e9543e1c893"></a>

### `SIGNALING_STATE_STABLE`

Значение `0` · Перечисление `SignalingState`

Не происходит никакого текущего обмена предложением и ответом. Это может означать, что [WebRTCPeerConnection](type-WebRTCPeerConnection.md) является новым (`STATE_NEW`) или что переговоры завершены и соединение установлено (`STATE_CONNECTED`).

<a id="entry-c6b05d3bb1f2dd"></a>

### `SIGNALING_STATE_HAVE_LOCAL_OFFER`

Значение `1` · Перечисление `SignalingState`

Локальный узел вызвал `set_local_description`, передав SDP, представляющий предложение (обычно созданное путем вызова `create_offer`), и предложение было успешно применено.

<a id="entry-5db1637eb7ab55"></a>

### `SIGNALING_STATE_HAVE_REMOTE_OFFER`

Значение `2` · Перечисление `SignalingState`

Удаленный узел создал предложение и использовал сервер сигнализации для его доставки локальному узлу, который установил предложение в качестве удаленного описания, вызвав `set_remote_description`.

<a id="entry-8db3b450cffa77"></a>

### `SIGNALING_STATE_HAVE_LOCAL_PRANSWER`

Значение `3` · Перечисление `SignalingState`

Предложение, отправленное удаленным пиром, было применено, и ответ был создан и применен путем вызова `set_local_description`. Этот предварительный ответ описывает поддерживаемые форматы медиа и т. д., но может не включать полный набор кандидатов ICE. Дополнительные кандидаты будут доставлены отдельно позже.

<a id="entry-9014dc41f790a7"></a>

### `SIGNALING_STATE_HAVE_REMOTE_PRANSWER`

Значение `4` · Перечисление `SignalingState`

Предварительный ответ был получен и успешно применен в ответ на предложение, ранее отправленное и установленное путем вызова `set_local_description`.

<a id="entry-2a03e0bb61e668"></a>

### `SIGNALING_STATE_CLOSED`

Значение `5` · Перечисление `SignalingState`

[WebRTC PeerConnection] было закрыто.

## Реализация в исходниках

- [modules/webrtc/webrtc_peer_connection.cpp](../source/modules/8ebcac4333c336.html)
