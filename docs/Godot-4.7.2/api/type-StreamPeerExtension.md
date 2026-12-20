# StreamPeerExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StreamPeer](type-StreamPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeerExtension.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-ae106bc51481d1"></a>

### `_get_available_bytes() → int`

Модификаторы `virtual required const`

Обработчик операции `StreamPeer.get_available_bytes`. Контракт базового метода приведён ниже.

Возвращает количество байтов, доступных этому [StreamPeer](type-StreamPeer.md).

<a id="entry-eecacad2423608"></a>

### `_get_data(r_buffer: uint8_t*, r_bytes: int, r_received: int32_t*) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обработчик операции `StreamPeer.get_data`. Контракт базового метода приведён ниже.

Возвращает фрагмент данных с полученными байтами в виде массива [Array](type-Array.md), содержащего два элемента: константу `Error` и массив [PackedByteArray](type-PackedByteArray.md). `bytes` — количество байтов, которые необходимо получить. Если байтов недостаточно, функция будет блокироваться до тех пор, пока не будет получено необходимое количество.

<a id="entry-2fa0522a4eb34b"></a>

### `_get_partial_data(r_buffer: uint8_t*, r_bytes: int, r_received: int32_t*) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обработчик операции `StreamPeer.get_partial_data`. Контракт базового метода приведён ниже.

Возвращает фрагмент данных с полученными байтами в виде массива [Array](type-Array.md), содержащего два элемента: константу `Error` и массив [PackedByteArray](type-PackedByteArray.md). `bytes` — количество байтов, которые необходимо получить. Если байтов недостаточно, функция вернет фактическое количество полученных байтов.

<a id="entry-19302516456225"></a>

### `_put_data(data: const uint8_t*, bytes: int, r_sent: int32_t*) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обработчик операции `StreamPeer.put_data`. Контракт базового метода приведён ниже.

Отправляет часть данных через соединение, блокируя при необходимости, пока данные не будут отправлены. Эта функция возвращает код `Error`.

<a id="entry-ce1cf332593d7e"></a>

### `_put_partial_data(data: const uint8_t*, bytes: int, r_sent: int32_t*) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обработчик операции `StreamPeer.put_partial_data`. Контракт базового метода приведён ниже.

Отправляет часть данных через соединение. Если все данные не могут быть отправлены сразу, будет отправлена только часть. Эта функция возвращает два значения: код `Error` и целое число, описывающее, сколько данных было фактически отправлено.

## Реализация в исходниках

- [core/io/stream_peer.cpp](../source/core/d3345991b1f1dd.html)
