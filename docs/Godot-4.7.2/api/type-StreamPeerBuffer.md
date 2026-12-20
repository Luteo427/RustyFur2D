# StreamPeerBuffer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StreamPeer](type-StreamPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeerBuffer.xml)

Потоковый узел, используемый для обработки двоичных потоков данных.

Одноранговый узел потока буфера данных, который использует массив байтов в качестве потока. Этот объект может использоваться для обработки двоичных данных из сетевых сеансов. Для обработки двоичных данных, хранящихся в файлах, можно использовать [FileAccess](type-FileAccess.md) напрямую.
Объект [StreamPeerBuffer](type-StreamPeerBuffer.md) хранит внутренний курсор, который является смещением в байтах относительно начала буфера. Операции Get и Put выполняются в позиции курсора и перемещают курсор соответствующим образом.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[stream_peer.cpp, строка 600](../source/core/d3345991b1f1dd.html#f52)

Очищает `data_array` и сбрасывает курсор.

<a id="entry-f150fd69cc51c9"></a>

### `duplicate() → StreamPeerBuffer`

[stream_peer.cpp, строка 605](../source/core/d3345991b1f1dd.html#f53)

Модификаторы `const`

Возвращает новый [StreamPeerBuffer](type-StreamPeerBuffer.md) с тем же содержимым `data_array`.

<a id="entry-d6134bc5f1dfbe"></a>

### `get_position() → int`

[stream_peer.cpp, строка 583](../source/core/d3345991b1f1dd.html#f48)

Модификаторы `const`

Возвращает текущую позицию курсора.

<a id="entry-9e4ca694c5872c"></a>

### `get_size() → int`

[stream_peer.cpp, строка 579](../source/core/d3345991b1f1dd.html#f47)

Модификаторы `const`

Возвращает размер `data_array`.

<a id="entry-8c003e68bb56a6"></a>

### `resize(size: int) → void`

[stream_peer.cpp, строка 587](../source/core/d3345991b1f1dd.html#f49)

Изменяет размер `data_array`. Это *не* обновляет курсор.

<a id="entry-6c499aaae0b4a2"></a>

### `seek(position: int) → void`

[stream_peer.cpp, строка 573](../source/core/d3345991b1f1dd.html#f46)

Перемещает курсор в указанную позицию. `position` должен быть допустимым индексом `data_array`.

## Свойства

<a id="entry-25ed4127b67c03"></a>

### `data_array`

Тип `PackedByteArray` · Запись `set_data_array` · Чтение `get_data_array` · По умолчанию `PackedByteArray()`

Базовый буфер данных. Установка этого значения сбрасывает курсор.

## Дополнительные методы в дампе Windows

<a id="entry-33406a902d0ae8"></a>

### `set_data_array(data: PackedByteArray) → void`

[stream_peer.cpp, строка 591](../source/core/d3345991b1f1dd.html#f50)

Записывает значение свойства `data_array`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aab9c9f816da9a"></a>

### `get_data_array() → PackedByteArray`

[stream_peer.cpp, строка 596](../source/core/d3345991b1f1dd.html#f51)

Возвращает значение свойства `data_array`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/io/stream_peer.cpp](../source/core/d3345991b1f1dd.html)
