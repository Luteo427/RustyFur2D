# OggPacketSequence

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/ogg/doc_classes/OggPacketSequence.xml)

Последовательность пакетов Ogg.

Последовательность пакетов Ogg.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-1ecba5f6c7be0f"></a>

### `get_length() → float`

[ogg_packet_sequence.cpp, строка 103](../source/modules/a9e5abfdb16647.html#f8)

Модификаторы `const`

Продолжительность этого потока в секундах.

## Свойства

<a id="entry-c68fbb6dd2574f"></a>

### `granule_positions`

Тип `PackedInt64Array` · Запись `set_packet_granule_positions` · Чтение `get_packet_granule_positions` · По умолчанию `PackedInt64Array()`

Содержит позиции гранул для каждой страницы в этой последовательности пакетов.

<a id="entry-7434fec8a3e2c6"></a>

### `packet_data`

Тип `Array[]` · Запись `set_packet_data` · Чтение `get_packet_data` · По умолчанию `[]`

Содержит необработанные пакеты, составляющие этот OggPacketSequence.

<a id="entry-33cc0d5fe9da94"></a>

### `sampling_rate`

Тип `float` · Запись `set_sampling_rate` · Чтение `get_sampling_rate` · По умолчанию `0.0`

Содержит информацию о частоте дискретизации этой последовательности. Должен быть установлен другим классом, который фактически понимает кодек.

## Дополнительные методы в дампе Windows

<a id="entry-f5c3a3cd9fc45c"></a>

### `set_packet_data(packet_data: typedarray::Array) → void`

[ogg_packet_sequence.cpp, строка 46](../source/modules/a9e5abfdb16647.html#f1)

Записывает значение свойства `packet_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-db7836019d5641"></a>

### `get_packet_data() → typedarray::Array`

[ogg_packet_sequence.cpp, строка 59](../source/modules/a9e5abfdb16647.html#f2)

Возвращает значение свойства `packet_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-feefd213527cb2"></a>

### `set_packet_granule_positions(granule_positions: PackedInt64Array) → void`

[ogg_packet_sequence.cpp, строка 71](../source/modules/a9e5abfdb16647.html#f3)

Записывает значение свойства `granule_positions`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00a9b41fd980bf"></a>

### `get_packet_granule_positions() → PackedInt64Array`

[ogg_packet_sequence.cpp, строка 80](../source/modules/a9e5abfdb16647.html#f4)

Возвращает значение свойства `granule_positions`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-54a78a8b4ba8ad"></a>

### `set_sampling_rate(sampling_rate: float) → void`

[ogg_packet_sequence.cpp, строка 88](../source/modules/a9e5abfdb16647.html#f5)

Записывает значение свойства `sampling_rate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-46ce49fd7581fe"></a>

### `get_sampling_rate() → float`

[ogg_packet_sequence.cpp, строка 92](../source/modules/a9e5abfdb16647.html#f6)

Возвращает значение свойства `sampling_rate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/ogg/ogg_packet_sequence.cpp](../source/modules/a9e5abfdb16647.html)
- [modules/ogg/ogg_packet_sequence.h](../source/modules/110755ffa63b38.html)
