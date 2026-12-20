# Buffers

[Алфавитный указатель](../Функции.md)

## buffer_async_group_begin

`buffer_async_group_begin(groupname)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция называется, когда вы хотите начать сохранение нескольких буферов в нескольких файлах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupname` | `String` | Обязательный | Название группы (как строки). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is called when you want to begin the saving out of multiple buffers to multiple files.

`groupname` — The name of the group (as a string).

</details>

**Особенности применения**

- Синтаксис и символы, допускаемые в имени группы/дирекции, варьируются на основе целевой платформы. Создание песчаного ящика на платформах рабочего стола также повлияет на каталоги, которые вы можете сохранить; больше информации см.: Файл Система
- ПРИМЕЧАНИЕ для некоторых платформ консоли (например, PlayStation) в качестве описания слота будет использоваться название группы, и использование этой функции поможет избежать получения UI-шоу для каждого сохраненного файла.
- Название группы является струной и будет использоваться в качестве имени каталога для того, где сохранены файлы, и будет использоваться в качестве части файлового пути при загрузке файлов из внешней группы асинков (используя любую из функций buffer_load).

[Карточка темы](../Темы/Buffers.md#p-c94c6a5a50af) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_begin.htm)

## buffer_async_group_end

`buffer_async_group_end()` → `Real`

**Статус** — Pure=`false`.

Эта функция завершает определение буферной группы асинков и начинает сохранять файлы.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function finishes the definition of a buffer async group and starts the saving of the files.

</details>

**Особенности применения**

- Вы должны были предварительно позвонить в функцию buffer_async_group_begin для запуска группы, затем вызвать функцию buffer_save_async для каждого файла, который вы хотите сохранить (или buffer_load_async для загрузки буферов).
- Функция buffer_async_group_end может быть вызвана из любого события, и так как она асинхронна, ответный звонок может быть почти мгновенным или может занять несколько секунд.

[Карточка темы](../Темы/Buffers.md#p-73279c7ead69) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_end.htm)

## buffer_async_group_option

`buffer_async_group_option(option, value)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает некоторые варианты для буферной группы, которая будет сохранена/загружена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `option` | `String` | Обязательный | Вариант, который можно установить. |
| `value` | `Any` | Обязательный | Значение для установки (может быть струной или реальным в зависимости от опции). |

Подсказка имён компилятора — `buffer_async_group_option(optionname,optionvalue)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets some platform-specific options for the buffer group being saved/loaded.

`option` — The option to set.

`value` — The value to set (can be string or real, depending on the option).

</details>

**Особенности применения**

- Эта функция применима только к целям PlayStation, Xbox и Nintendo Swit. На всех остальных мишенях она ничего не сделает.

[Карточка темы](../Темы/Buffers.md#p-f29d8b63fd1a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_option.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_option.htm)

## buffer_base64_decode

`buffer_base64_decode(string)` → `Id.Buffer`

**Статус** — Pure=`true`.

Эта функция декодирует базовый 64 закодированную строку (созданную с помощью функции buffer_base64_encode) в новый буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Закодированная строка базы 64 для декодирования |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function decodes a base64 encoded string (created using the buffer_base64_encode function) into a new buffer.

`string` — The base64 encoded string to decode

</details>

**Особенности применения**

- Важно убрать из памяти такие динамическо созданные ресурсы, когда они больше не нужны, чтобы предотвратить утечку памяти, так что когда вы закончите с буфером, который вы создали, вы должны освободить его снова используя buffer_delete.
- Ѕутер создан как одно байт, соединенный с «растением».

[Карточка темы](../Темы/Buffers.md#p-721ad281464e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode.htm)

## buffer_base64_decode_ext

`buffer_base64_decode_ext(buffer, string, offset)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция декодирует базовый 64 закодированную строку (созданную с помощью функции buffer_base64_encode) в буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для расшифровки строки. |
| `string` | `String` | Обязательный | Базовая 64 закодированная струна для расшифровки. |
| `offset` | `Real` | Обязательный | Данные о скидке. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function decodes a base64 encoded string (created using the buffer_base64_encode function) into a buffer.

`buffer` — The index of the buffer to decode the string into.

`string` — The base64 encoded string to decode.

`offset` — The data offset value.

</details>

**Особенности применения**

- В отличие от функции buffer_base64_decode, это не создаст буфера для вас, а скорее вы должны были создать буфер (см. buffer_create), который вы бы затем использовали с этой функцией.

[Карточка темы](../Темы/Buffers.md#p-d8f3a7158270) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode_ext.htm)

## buffer_base64_encode

`buffer_base64_encode(buffer, offset, size)` → `String`

**Статус** — Pure=`true`.

Эта функция преобразует данные в данном буфере в закодированную строку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `offset` | `Real` | Обязательный | Данные о скидке. |
| `size` | `Real` | Обязательный | Размер буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function converts the data in the given buffer into a base64 encoded string.

`buffer` — The index of the buffer to use.

`offset` — The data offset value.

`size` — The size of the buffer.

</details>

**Особенности применения**

- Base64 — широко используемый кодирующий механизм, который часто используется для любого средства, которое нужно хранить или передавать через Интернет в качестве текста и делает вывод нечитаемым для человеческого глаза.
- Для использования этой функции необходимо указать уже созданный буфер, значение смещения (которое является точкой в буфере, где вы хотите начать кодирование), а также размер буферной памяти в байтах для кодирования.

[Карточка темы](../Темы/Buffers.md#p-33d3347a4698) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_base64_encode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_base64_encode.htm)

## buffer_compress

`buffer_compress(buffer, offset, size)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно сжимать часть (или все) буфера с помощью сжатия злиба. Функция возвращает новое идентификационное значение буфера для сжатого буфера или значение меньше 0, если оно не сработало по какой-либо причине. Эта функция не изменит оригинальный буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для сжатия. |
| `offset` | `Real` | Обязательный | Смещение в буфере до компресса (в байтах). |
| `size` | `Real` | Обязательный | Размер буферной зоны для сжимания (в байтах) или перехода -1 для сжимания всего буфера. |

Подсказка имён компилятора — `buffer_compress(bufferid,offset,size)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can compress part (or all) of a buffer using zlib compression. The function will return a new buffer ID value for the compressed buffer, or a value less than 0 if it has failed for any reason. This function will not alter the original buffer.

`buffer` — The index of the buffer to compress.

`offset` — The offset within the buffer to compress (in bytes).

`size` — The size of the buffer area to compress (in bytes) or pass -1 to compress the entire buffer.

</details>

**Особенности применения**

- Вы поставляете буфер для сжимания (по возврату на buffer_create), смещение внутри буфера для использования в байтах, и размер буферных данных для сжимания (также в байтах).
- Функция не изменяет первоначального буфера.

[Карточка темы](../Темы/Buffers.md#p-19e0ca53ac6a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_compress.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_compress.htm)

## buffer_copy

`buffer_copy(src_buffer, src_offset, size, dest_buffer, dest_offset)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для копирования сегмента (или всего) данных, хранящихся в одном буфере, в другой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `src_buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно скопировать. |
| `src_offset` | `Real` | Обязательный | Данные, которые будут скопированы в байтах, будут сведены в таблицу. |
| `size` | `Real` | Обязательный | Размер копируемых данных (в байтах). |
| `dest_buffer` | `Id.Buffer` | Обязательный | Указатель буфера, который следует скопировать. |
| `dest_offset` | `Real` | Обязательный | Зачет расходов на копирование данных в (байт). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to copy a segment (or all) of the data stored in one buffer to another.

`src_buffer` — The index of the buffer to copy from.

`src_offset` — The data offset to start copying from (in bytes).

`size` — The size of the data to copy (in bytes).

`dest_buffer` — The index of the buffer to copy to.

`dest_offset` — The offset position to copy the data to (in bytes).

</details>

**Особенности применения**

- При использовании двух буферов и копировании из одного в другой оба буфера должны были быть созданы ранее с использованием функции buffer_create (например), и вы можете указать скидку данных (в байтах) для начальной точки данных, подлежащих копированию из исходного буфера по отношению к началу буфера, а также другую стирку данных для определения положения для копирования данных в буфере назначения.
- Этот пример инициализирует буферы так же, как и пример 1, т.е. он создает два буфера размера 2048 года и заполняет первый случайным байтом.

[Карточка темы](../Темы/Buffers.md#p-f2450f3f65fc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_copy.htm)

## buffer_copy_from_vertex_buffer

`buffer_copy_from_vertex_buffer(vertex_buffer, start_vertex, num_vertices, dest_buffer, dest_offset)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для копирования некоторых (или всех) данных вершины, хранящихся в одном буфере вершин, в ранее созданный обычный буфер. При копировании из буфера вершин в обычный буфер с этой функцией оба буфера должны были быть созданы ранее (например, с использованием функций vertex_create_buffer() и buffer_create(). Вы можете указать диапазон данных вершины, которые вы хотите скопировать в буфере, где начальный вершина может быть где угодно между 0 и числом вершин -1, и вы можете дать число вершин от этой точки до копирования. Вы можете использовать функцию vertex_get_number() на буфере вершин, чтобы получить общее количество вершин. Наконец, вы даете буферный индекс для копирования данных вершины, а также данные для определения положения для копирования данных вершины в буфер назначения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `vertex_buffer` | `Id.VertexBuffer` | Обязательный | Индекс буфера вершины, который можно скопировать. |
| `start_vertex` | `Real` | Обязательный | Начинаю вершину. |
| `num_vertices` | `Real` | Обязательный | Общее количество вершин, которые нужно использовать. |
| `dest_buffer` | `Id.Buffer` | Обязательный | Указатель буфера, который следует скопировать. |
| `dest_offset` | `Real` | Обязательный | Зачет расходов на копирование данных в (байт). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to copy some (or all) of the vertex data stored in one vertex buffer into a previously created regular buffer. When copying from a vertex buffer into a regular buffer with this function, both buffers must have previously been created (using the vertex_create_buffer() and buffer_create() functions, for example). You can specify the range of vertex data that you wish to copy into the buffer, where the start vertex can be anywhere between 0 and the number of vertices -1, and you can give the number of vertices from that point on to copy. You can use the function vertex_get_number() on the vertex buffer to get the total number of vertices stored. Finally you give the buffer index to copy the vertex data into, as well as a data offset to define the position to copy the vertex data to in the destination buffer.

`vertex_buffer` — The index of the vertex buffer to copy from.

`start_vertex` — The starting vertex.

`num_vertices` — The total number of vertices to use.

`dest_buffer` — The index of the buffer to copy to.

`dest_offset` — The offset position to copy the data to (in bytes).

</details>

**Особенности применения**

- При копировании из буфера вершин в обычный буфер с этой функцией оба буфера должны были быть созданы ранее (например, с использованием функций vertex_create_buffer и buffer_create).

[Карточка темы](../Темы/Buffers.md#p-d0b25f6877f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_copy_from_vertex_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_copy_from_vertex_buffer.htm)

## buffer_copy_stride

`buffer_copy_stride(src_buffer, src_offset, src_size, src_stride, src_count, dest_buffer, dest_offset, dest_stride)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для копирования нескольких записей данных из одного буфера в другой, с возможностью указания различных шагов между отдельными позициями как в исходном, так и в пункте назначения. Эта функция учитывает типы обоих буферов. Если буфер имеет фиксированный размер или не является буфером для упаковки, процесс копирования прекращается, когда положение чтения или записи превышает диапазон буфера. Первоначальная позиция чтения и записи может быть отрицательной, и в этом случае они рассчитываются по окончании данного буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `src_buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно скопировать. |
| `src_offset` | `Real` | Обязательный | Данные, зачитываемые для начала копирования из (в байтах). Если это отрицательно, то это смещение рассчитывается по окончании буфера. |
| `src_size` | `Real` | Обязательный | Размер единого ввода данных (в байтах) должен быть неотрицательным значением. |
| `src_stride` | `Real` | Обязательный | Количество байтов с начала одной позиции до начала следующей записи в исходном буфере. Если отрицательно, то исходный буфер перемещается назад. |
| `src_count` | `Real` | Обязательный | Количество записей данных, которые нужно копировать. |
| `dest_buffer` | `Id.Buffer` | Обязательный | Указатель буфера, который следует скопировать. |
| `dest_offset` | `Real` | Обязательный | Если величина компенсации не соответствует величине, то она рассчитывается по окончании буфера. |
| `dest_stride` | `Real` | Обязательный | Желаемый путь между позициями, когда они копируются в буфер назначения (в байтах). Если он отрицательный, то буфер назначения пересекается назад. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to copy multiple data entries from one buffer to another, with the ability to specify different strides between individual entries in both the source and the destination buffers. The function takes into account the types of both buffers. If a buffer has a fixed size or is not a wrap buffer, the copying process will stop when the read or write position exceeds the buffer's range. Initial read and write positions can be negative, in which case they are computed from the end of given buffer.

`src_buffer` — The index of the buffer to copy from.

`src_offset` — The data offset to start copying from (in bytes). If negative, then the offset is computed from the end of the buffer.

`src_size` — The size of a single data entry (in bytes). Must be a non-negative value.

`src_stride` — The number of bytes from the beginning of one entry to the beginning of the following entry in the source buffer. If negative, then the source buffer is traversed backwards.

`src_count` — The number of data entries to copy. Must be a non-negative value.

`dest_buffer` — The index of the buffer to copy to.

`dest_offset` — The offset position to copy the data to (in bytes). If negative, then the offset is computed from the end of the buffer.

`dest_stride` — The desired stride between entries when copied to the destination buffer (in bytes). If negative, then the destination buffer is traversed backwards.

</details>

**Особенности применения**

- Вы можете использовать эту функцию с буферами, которые хранят предметы и их атрибуты структурированным образом, например данные игр, вершины или любые другие данные в известном формате.
- Звонок функции, относящийся к приведенной выше диаграмме, выглядит следующим образом: buffer_copy_stride(src_buffer, 6, 2, 6, 3, dest_buffer, 8, 2);
- Вы можете интерпретировать источник компенсации как сумму двух вычетов: вычет на начало данных о позиции и вычет в рамках позиции (т.е.

[Карточка темы](../Темы/Buffers.md#p-2adae1374e03) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_copy_stride.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_copy_stride.htm)

## buffer_crc32

`buffer_crc32(buffer, offset, size)` → `Real`

**Статус** — Pure=`true`.

Эта функция будет принимать входные данные из буфера и возвращать хеш-чек RC32, который является 32 бит-полным значением для данного региона.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `offset` | `Real` | Обязательный | Данные о скидке. |
| `size` | `Real` | Обязательный | Размер буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take input data from a buffer and returns a CRC32 checksum hash, which is a 32 bit integer value for the given region.

`buffer` — The index of the buffer to use.

`offset` — The data offset value.

`size` — The size of the buffer.

</details>

**Особенности применения**

- Вы определяете буфер для использования, затем значение смещения (в байтах) для того, с чего начать, а затем размер (в снова байтах) для региона, который должен быть ухеширован, и функция возвращает 32 бит целое значение для этого региона.

[Карточка темы](../Темы/Buffers.md#p-1bda95ac6fee) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_crc32.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_crc32.htm)

## buffer_create

`buffer_create(size, type, alignment)` → `Id.Buffer`

**Статус** — Pure=`false`.

Выделяет буфер заданного начального размера в байтах. Вид буфера задаёт поведение при достижении границы, а выравнивание влияет на размещение записываемых значений. Возвращает дескриптор для доступа и последующего освобождения через buffer_delete.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `size` | `Real` | Обязательный | Размер (в байтах) буфера. |
| `type` | `Constant.BufferType` | Обязательный | Тип буфера для создания. |
| `alignment` | `Real` | Обязательный | Регулировка байта буфера |

Подсказка имён компилятора — `buffer_create(size, buffer_type, alignment)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You use this function to allocate a portion of memory as a buffer in your game, with the function returning the unique buffer id that should be stored in a variable and used for all further function calls to the buffer.

`size` — The size (in bytes) of the buffer.

`type` — The type of buffer to create.

`alignment` — The byte alignment for the buffer

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Байт-увязка может иметь очень важное значение, поскольку неправильный выбор может отрицательно сказаться на эффективности работы.
- ВАЖНИЙ Вы не можете создать буферы, которые будут иметь 2 гибибита (2 147 483 648 байтов) или больше.
- Важно убрать из памяти такие динамическо созданные ресурсы, когда они больше не нужны, чтобы предотвратить утечку памяти, так что когда вы закончите с буфером, который вы создали, вы должны освободить его снова используя buffer_delete.
- Функция распределяет часть памяти буфера, которая затем может быть использована для хранения различных типов данных (определяемых при записи в буфер с использованием функции buffer_write, buffer_poke или buffer_fill).
- Для определения типа буфера могут использоваться следующие константы:
- Помимо буферного типа, вам также придется установить регулировку байта для буфера.

[Карточка темы](../Темы/Buffers.md#p-aa0c17692cb0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_create.htm)

## buffer_create_from_vertex_buffer

`buffer_create_from_vertex_buffer(vertex_buffer, type, alignment)` → `Id.Buffer`

**Статус** — Pure=`false`.

Вы используете эту функцию для распределения части памяти в качестве буфера в вашей игре, заполненного данными из ранее созданного буфера вершин.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `vertex_buffer` | `Id.VertexBuffer` | Обязательный | Связи с индексом вершин для использования. |
| `type` | `Constant.BufferType` | Обязательный | Тип буфера для создания. |
| `alignment` | `Real` | Обязательный | Регулировка байта буфера |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You use this function to allocate a portion of memory as a buffer in your game filled with the data from a previously created vertex buffer.

`vertex_buffer` — The vertex buffer index to use.

`type` — The type of buffer to create.

`alignment` — The byte alignment for the buffer

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ буфера вершины 1 байт гармонизированы, но вы можете создать буфер с любой корректировкой в зависимости от того, как вы хотите обрабатывать данные, поскольку данные вершины являются просто копией первичной памяти в буфер.
- Важно убрать из памяти такие динамическо созданные ресурсы, когда они больше не нужны, чтобы предотвратить утечку памяти, так что когда вы закончите с буфером, который вы создали, вы должны освободить его снова используя buffer_delete.
- ПРИМЕЧАНИЕ буфер вершин, используемый для создания нового буфера, также не удаляется из памяти, и вы должны использовать функцию vertex_delete_buffer, когда она больше не требуется.
- Функция возвращает ссылку на буфер, который должен храниться в переменной и использоваться для всех дополнительных функций ссылки на буфер.
- Помимо буферного типа, вам также придется установить регулировку байта для буфера.

[Карточка темы](../Темы/Buffers.md#p-b515461aff3c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer.htm)

## buffer_create_from_vertex_buffer_ext

`buffer_create_from_vertex_buffer_ext(vertex_buffer, type, alignment, start_vertex, num_vertices)` → `Id.Buffer`

**Статус** — Pure=`false`.

Вы используете эту функцию для распределения части памяти в качестве буфера в вашей игре, заполненного данными из ранее созданного буфера вершин.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `vertex_buffer` | `Id.VertexBuffer` | Обязательный | Связи с индексом вершин для использования. |
| `type` | `Constant.BufferType` | Обязательный | Тип буфера для создания. |
| `alignment` | `Real` | Обязательный | Регулировка байта буфера |
| `start_vertex` | `Real` | Обязательный | Начинаю вершину. |
| `num_vertices` | `Real` | Обязательный | Общее количество вершин, которые нужно скопировать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You use this function to allocate a portion of memory as a buffer in your game filled with the data from a previously created vertex buffer.

`vertex_buffer` — The vertex buffer index to use.

`type` — The type of buffer to create.

`alignment` — The byte alignment for the buffer

`start_vertex` — The starting vertex.

`num_vertices` — The total number of vertices to copy.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ буфера вершины 1 байт гармонизированы, но вы можете создать буфер с любой корректировкой в зависимости от того, как вы хотите обрабатывать данные, поскольку данные вершины являются просто копией первичной памяти в буфер.
- Важно убрать из памяти такие динамическо созданные ресурсы, когда они больше не нужны, чтобы предотвратить утечку памяти, так что когда вы закончите с буфером, который вы создали, вы должны освободить его снова используя buffer_delete.
- Функция возвращает ссылку на буфер, который должен храниться в переменной и использоваться для всех дополнительных функций ссылки на буфер.
- Помимо буферного типа, вам также придется установить регулировку байта для буфера.
- Два последних аргумента используются для уточнения диапазона данных вершины, которые вы хотите скопировать в недавно созданный буфер.

[Карточка темы](../Темы/Buffers.md#p-35c4e8c72f4a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer_ext.htm)

## buffer_decompress

`buffer_decompress(buffer)` → `Id.Buffer`

**Статус** — Pure=`false`.

С помощью функции можно размягчить ранее сжатый буфер с помощью сжатия злиба. Если декомпрессия не сработала (например, вы поставляете буфер, который не был сжат), то функция вместо этого возвращает значение менее 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для декомпрессии. |

Подсказка имён компилятора — `buffer_decompress(bufferId)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can decompress a previously compressed buffer using zlib compression. If the decompression has failed (for example, you are supplying a buffer that hasn't been compressed) then the function will instead return a value less than 0.

`buffer` — The index of the buffer to decompress.

</details>

**Особенности применения**

- Вы поставляете буфер для декомпрессии, и функция возвращает новый буфер, содержащий некомпрессированные данные.

[Карточка темы](../Темы/Buffers.md#p-1f9ba6964351) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_decompress.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_decompress.htm)

## buffer_delete

`buffer_delete(buffer)` → `Undefined`

**Статус** — Pure=`false`.

Освобождает память указанного буфера. Дескриптор после удаления теряет силу.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Указатель буфера, подлежащий удалению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function deletes a buffer previously created using buffer_create from memory, releasing the resources used to create it and removing any data that it may currently contain.

`buffer` — The index of the buffer to delete.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Важно всегда удалять из памяти любые динамически созданные ресурсы, когда они больше не нужны для предотвращения утечки памяти.
- ВАЖНИЙ, когда вы создаете буфер, ссылка на новый буфер возвращается. После уничтожения буфера мы рекомендуем установить переменную, которая содержит буферную ссылку на -1.

[Карточка темы](../Темы/Buffers.md#p-5fc3b0ba53bf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_delete.htm)

## buffer_exists

`buffer_exists(buffer)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, существует ли данный буфер в памяти или нет. Если он существует, функция возвращается true, а в противном случае он возвращает false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks whether the given buffer exists in memory or not. If it does, the function will return true, otherwise it will return false.

`buffer` — The index of the buffer to check.

</details>

[Карточка темы](../Темы/Buffers.md#p-d40da1a458fe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_exists.htm)

## buffer_fill

`buffer_fill(buffer, offset, type, value, size)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция заполняет ранее созданный буфер данным типом и значением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для заполнения. |
| `offset` | `Real` | Обязательный | Данные о скидке (в байтах). |
| `type` | `Constant.BufferDataType` | Обязательный | Тип данных, которые должны быть записаны в буфер. |
| `value` | `Any` | Обязательный | Данные для записи. |
| `size` | `Any` | Обязательный | Размер буфера (в байтах), который вы хотите заполнить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function fills a previously created buffer with a given data type and value.

`buffer` — The index of the buffer to fill.

`offset` — The data offset value (in bytes).

`type` — The type of data that is to be written to the buffer.

`value` — The data to write.

`size` — The size of the buffer (in bytes) that you wish to fill.

</details>

**Особенности применения**

- Данные, которые вы заполняете буфер, должны согласовываться с аргументом "типа" этой функции, что означает, что вы не можете попытаться заполнить строки и использовать неподписанный 16-битный целый тип, например.

[Карточка темы](../Темы/Buffers.md#p-fefdfabcb236) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_fill.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_fill.htm)

## buffer_get_address

`buffer_get_address(buffer)` → `Pointer`

**Статус** — Pure=`true`.

С помощью функции можно получить указатель на нескоро выровняемый адрес буфера. Это в основном для использования с расширениями, так как вы можете передать это значение через них, что позволит им получить доступ к буферным данным.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get a pointer to the raw, aligned buffer address. This is primarily for use with extensions as you can pass this value through to them, allowing them to access the buffer data.

`buffer` — The index of the buffer to use.

</details>

[Карточка темы](../Темы/Buffers.md#p-d519b0496d1e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_address.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_address.htm)

## buffer_get_alignment

`buffer_get_alignment(buffer)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает байт-регулирование данного буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the byte alignment of the given buffer.

`buffer` — The index of the buffer to check.

</details>

[Карточка темы](../Темы/Buffers.md#p-a61c86fc9d40) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_alignment.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_alignment.htm)

## buffer_get_size

`buffer_get_size(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает размер в байтах данного буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Buffer` | Обязательный | Индекс буфера для определения размера. |

Подсказка имён компилятора — `buffer_get_size(buffer)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the size in bytes of the given buffer.

`index` — The index of the buffer to get the size of.

</details>

[Карточка темы](../Темы/Buffers.md#p-032d6d6aa863) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_size.htm)

## buffer_get_surface

`buffer_get_surface(buffer, surface, offset)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно записывать информацию с поверхности в данный буфер. буфер должен был быть создан ранее и должен быть однобайтным буфером, достаточно большим для хранения данных для поверхности, которую вы собираетесь записать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `surface` | `Id.Surface` | Обязательный | Указатель используемой поверхности. |
| `offset` | `Real` | Обязательный | Данные о скидке (в байтах). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can write information from a surface to a given buffer. The buffer must have been created previously and should be a 1-byte aligned buffer large enough to store data for the surface you are going to write.

`buffer` — The index of the buffer to use.

`surface` — The index of the surface to use.

`offset` — The data offset value (in bytes).

</details>

**Особенности применения**

- Материал должен был быть создан раньше и должен быть однобайтовым буфером, достаточно большим для хранения данных по поверхности, которую вы собираетесь записать (если не уверен, используйте буфер роста или посмотрите пример на нижней части этой страницы).
- Информация о поверхности всегда будет записываться до начала буфера (независимо от положения поиска), но вы можете выбрать значение смещения (в байтах) для изменения позиции записи с начала буфера.
- Формат покрытия повлияет на то, как поверхность записывается в буфер, и в зависимости от формата будет использоваться таблица на титульной странице для информации о том, сколько пространства занимает каждая пиксель на поверхности.

[Карточка темы](../Темы/Buffers.md#p-e5c66f2348c8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface.htm)

## buffer_get_surface_depth

`buffer_get_surface_depth(buffer, surface, offset)` → `Bool`

**Статус** — Pure=`false`.

С помощью функции можно записать информацию из буфера глубины поверхности в данный буфер. буфер должен был быть создан ранее и должен быть однобайтным буфером, достаточно большим для хранения данных для поверхности, которую вы собираетесь записать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `surface` | `Id.Surface` | Обязательный | Указатель поверхности, глубина которой может использоваться. |
| `offset` | `Real` | Обязательный | Данные о скидке (в байтах). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can write information from a surface's depth buffer to a given buffer. The buffer must have been created previously and should be a 1-byte aligned buffer large enough to store data for the surface you are going to write.

`buffer` — The index of the buffer to use.

`surface` — The index of the surface whose depth buffer to use.

`offset` — The data offset value (in bytes).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция может быть поддержана не на всех платформах. Чтобы проверить, была ли копия успешной, вы можете проверить возвратное значение colean.
- Значения глубины записаны в буфере как 32-битные значения в плавающей точке (buffer_f32), причем значения варьируются от 0 (представляющие ближную плоскость) до 1 (представляющие дальнюю плоскость).
- Процесс копирования прекращается, как только границы буфера или поверхности достигаются.

[Карточка темы](../Темы/Buffers.md#p-a7da50b145ad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface_depth.htm)

## buffer_get_type

`buffer_get_type(buffer)` → `Constant.BufferType`

**Статус** — Pure=`true`.

Эта функция возвращает тип данного буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the type of the given buffer.

`buffer` — The index of the buffer to check.

</details>

**Особенности применения**

- Относительная величина будет одной из следующих постоянных величин:

[Карточка темы](../Темы/Buffers.md#p-7710d9a2f182) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_type.htm)

## buffer_get_used_size

`buffer_get_used_size(buffer)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает использованный размер данного буфера. Используемый размер - число байтов, написанных в буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the used size of the given buffer. The used size is the number of bytes that have been written to the buffer.

`buffer` — The index of the buffer to use.

</details>

[Карточка темы](../Темы/Buffers.md#p-f761f7ecc415) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_used_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_used_size.htm)

## buffer_load

`buffer_load(filename)` → `Id.Buffer`

**Статус** — Pure=`false`.

Эта функция используется для загрузки буфера, который ранее был сохранен с использованием функций buffer_save(), а также любых включенных файлов или файлов, загруженных извне.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Имя файла, из которого можно загрузить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to load a buffer that was previously saved using the buffer_save() functions, as well as any Included Files or files loaded externally.

`filename` — The name of the file to load from.

</details>

**Особенности применения**

- Важно убрать из памяти такие динамическо созданные ресурсы, когда они больше не нужны, чтобы предотвратить утечку памяти, так что когда вы закончите с буфером, который вы создали, вы должны освободить его снова используя buffer_delete.
- Он возвращает новый буфер, который создается функцией как «растущий» буфер (см. здесь) с байт-регулированием 1.

[Карточка темы](../Темы/Buffers.md#p-5cccee3cb3f1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load.htm)

## buffer_load_async

`buffer_load_async(buffer, filename, offset, size)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно загрузить файл, который вы создали ранее, используя функцию buffer_save() (или любую другую функцию для сохранения буферов) в буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, по которому можно загрузить. |
| `filename` | `String` | Обязательный | Название файла для загрузки. |
| `offset` | `Real` | Обязательный | Смещение в буфере для загрузки в (в байтах). |
| `size` | `Real` | Обязательный | Размер буферной зоны для загрузки (в байтах). |

Подсказка имён компилятора — `buffer_load_async(bufferid,filename,offset,size)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can load a file that you have created previously using the buffer_save() function (or any of the other functions for saving buffers) into a buffer.

`buffer` — The index of the buffer to load.

`filename` — The name of the file to load.

`offset` — The offset within the buffer to load to (in bytes).

`size` — The size of the buffer area to load (in bytes).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ к HTML.5, это предпочтительный метод загрузки файла, если вы загружаете его с сервера, а не с местного хранилища, поскольку синхронизация загрузки была депретирована на большинстве браузеров и в конечном счете будет устаревать.
- "Забор" определяет исходное положение в буфере для загрузки (в байтах), а "размер" - размер буферной зоны, которая должна загружаться из этого смещения (также в байтах).
- Функция возвращает уникальное ID-значение, которое затем может быть использовано в случае сохранения/загрузки асинхрона для проверки ID-значения async_load, как показано в расширенном примере ниже.

[Карточка темы](../Темы/Buffers.md#p-fa5d4dc07cf2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load_async.htm)

## buffer_load_ext

`buffer_load_ext(buffer, filename, offset)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет загружать данные буфера, которые ранее были сохранены с использованием функций buffer_save() в уже созданный буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, чтобы загрузиться. |
| `filename` | `String` | Обязательный | Имя файла, из которого можно загрузить. |
| `offset` | `Real` | Обязательный | Смещение в буфере для загрузки в (в байтах). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will load the buffer data that was previously saved using the buffer_save() functions into an already created buffer.

`buffer` — The index of the buffer to load into.

`filename` — The name of the file to load from.

`offset` — The offset within the buffer to load to (in bytes).

</details>

**Особенности применения**

- Вы проходите ранее созданный буфер для загрузки, затем сохраненный буферный файл для загрузки, и, наконец, смещение с начала буфера (в байтах), в который вы хотите загружать данные.
- Прочитайте страницу buffer_load для записок по конкретным платформам.

[Карточка темы](../Темы/Buffers.md#p-9d793ca9c3cc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load_ext.htm)

## buffer_load_partial

`buffer_load_partial(buffer, filename, offset, src_len, dest_offset)` → `Real`

**Статус** — Pure=`false`.

Эта функция загрузит некоторые из данных буфера, которые ранее были сохранены с использованием функций buffer_save() в уже созданный буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, по которому можно загрузить. |
| `filename` | `String` | Обязательный | Название файла для загрузки. |
| `offset` | `Real` | Обязательный | Смещение в буфере для загрузки в (в байтах). |
| `src_len` | `Real` | Обязательный | Длина части буфера для загрузки (в байтах). |
| `dest_offset` | `Real` | Обязательный | Компенсация, в которой можно начать помещать частичные данные в новый буфер (в байтах). |

Подсказка имён компилятора — `buffer_load_partial(buffer, filename, src_offset, src_len, dest_offset)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will load some of the buffer data that was previously saved using the buffer_save() functions into an already created buffer.

`buffer` — The index of the buffer to load.

`filename` — The name of the file to load.

`offset` — The offset within the buffer to load to (in bytes).

`src_len` — The length of the part of the buffer to load (in bytes).

`dest_offset` — The offset where to start putting the partial data in the new buffer (in bytes).

</details>

**Особенности применения**

- Вы обеспечиваете ранее созданный буфер для загрузки, путь к файлу для загрузки и смещение с начала буфера (в байтах), который вы хотите начать писать данные.
- Прочитайте страницу buffer_load для записок по конкретным платформам.

[Карточка темы](../Темы/Buffers.md#p-d743bc2f282d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load_partial.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load_partial.htm)

## buffer_md5

`buffer_md5(buffer, offset, size)` → `String`

**Статус** — Pure=`true`.

Эта функция берет входные данные из данного буфера (или части буфера) и возвращает 32-образную гексадековую хэшу MD5, которая является уникальной для этих данных. Таким образом вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой на внешний сервер (например).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `offset` | `Real` | Обязательный | Данные о скидке. |
| `size` | `Real` | Обязательный | Размер буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes the input data from a given buffer (or part of the buffer) and returns the 32-character hexadecimal MD5 hash that is unique to that data. In this way you can generate a secure key which can be stored and used to check the integrity of the information being sent to (or received from) an external server (for example).

`buffer` — The index of the buffer to use.

`offset` — The data offset value.

`size` — The size of the buffer.

</details>

**Особенности применения**

- При применении этого метода к буферам, использующим эту функцию, необходимо указывать буфер для использования, затем значение смещения (в байтах) для того, с чего начать, а затем размер (в байтах) для региона, который должен быть ухеширован.

[Карточка темы](../Темы/Buffers.md#p-1d7d619ea822) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_md5.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_md5.htm)

## buffer_peek

`buffer_peek(buffer, offset, type)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Функция buffer_peek читает часть данных определенного типа из данного буфера в произвольном положении смещения (в байтах). Вопреки buffer_read(), эта функция не использует или не изменяет текущее положение буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `offset` | `Real` | Обязательный | Положение смещения (в байтах) в буфере для чтения данных из данного буфера. |
| `type` | `Constant.BufferDataType` | Обязательный | Тип данных, которые должны быть считываны из буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

The buffer_peek function reads a piece of data of a certain type from the given buffer at an arbitrary offset position (in bytes). Contrary to buffer_read(), however, this function doesn't use or change the buffer's current "seek" position.

`buffer` — The index of the buffer to use.

`offset` — The offset position (in bytes) within the buffer to read the given data from.

`type` — The type of data that is to be read from the buffer.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Использование неверного типа данных для считываемых данных приведет к ошибочным значениям!
- Как и функция buffer_read, эта функция также читает данные из буфера.
- Если функция успешно функционирует, она возвращает считываемое значение (реальное, струна, булевое и т.д.), если оно не срабатывает, она возвращает просто undefined.

[Карточка темы](../Темы/Buffers.md#p-776b9d4cc9f9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_peek.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_peek.htm)

## buffer_poke

`buffer_poke(buffer, offset, type, value)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно записать данные в буфер при заданной перестановке, не меняя позицию запроса. Это отличается от buffer_write(), которая использует текущую позицию поиска как зачет и авансирование, что с количеством написанных байтов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `offset` | `Real` | Обязательный | Положение (в байтах) в буфере для записи данных. |
| `type` | `Constant.BufferDataType` | Обязательный | Тип данных, которые должны быть записаны в буфер. |
| `value` | `Any` | Обязательный | Данные, которые следует добавить в буфер, в соответствии с указанным типом. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can write data into a buffer at the specified offset, without changing the seek position. This is different from buffer_write(), which uses the current seek position as the offset and advances that with the amount of bytes written.

`buffer` — The index of the buffer to use.

`offset` — The offset position (in bytes) within the buffer to write the given data to.

`type` — The type of data that is to be written to the buffer.

`value` — The data to add to the buffer, in accordance with the type specified.

</details>

**Особенности применения**

- Вы поставляете функцию буфером, а затем зажимное положение от начала буфера (в байтах) в пределах этого буфера для записи, а также тип данных и значение, которое должно быть записано.

[Карточка темы](../Темы/Buffers.md#p-c17e9b2a401b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_poke.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_poke.htm)

## buffer_read

`buffer_read(buffer, type)` → `ArgumentIdentity`

**Статус** — Pure=`false`.

Эта функция может использоваться для чтения данных из ранее созданного буфера. Отчётное значение будет зависеть от типа данных, которые вы читаете, и который сам по себе определяется константами BufferData Type.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который следует читать. |
| `type` | `Constant.BufferDataType` | Обязательный | Тип данных, которые должны быть считываны из буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to read data from a previously created buffer. The return value will depend on the type of data that you are reading, which in itself is defined by one of the BufferDataType constants.

`buffer` — The index of the buffer to read from.

`type` — The type of data that is to be read from the buffer.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы можете использовать buffer_peek, чтобы получить значение в любом месте буфера без изменения положения запроса.
- ПРИМЕЧАНИЕ С использованием неверного типа данных для считываемых данных приведет к возвращению ошибочных значений.
- ПРИМЕЧАНИЕ Чтение buffer_s32 или buffer_u32 на HTML5 возвращает значение как реальное, что является 64-битным двойным, поскольку интуиция 32 не поддерживается на этой платформе.
- После выполнения функции зачитывается число считываемых байтов.
- Поскольку функция читает содержимое, начиная с текущего положения буфера, вы должны убедиться, что это правильно установлено до вызова функции - иначе вы получите либо неправильные результаты, либо вообще ничего не будет возвращено.

[Карточка темы](../Темы/Buffers.md#p-3d433c1385b3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_read.htm)

## buffer_resize

`buffer_resize(buffer, newsize)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно переоформить данный буфер, чтобы он был размером (в байтах), который вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для изменения размера. |
| `newsize` | `Real` | Обязательный | Новый размер буфера (в байтах). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can resize a given buffer to be the size (in bytes) that you specify.

`buffer` — The index of the buffer to change the size of.

`newsize` — The new size of the buffer (in bytes).

</details>

[Карточка темы](../Темы/Buffers.md#p-c20a8e082543) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_resize.htm)

## buffer_save

`buffer_save(buffer, filename)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сохранить содержимое буфера в файле, готовый к считыванию в память с помощью функции buffer_load().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для сохранения. |
| `filename` | `String` | Обязательный | Имя файла, чтобы сохранить как. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can save the contents of a buffer to a file, ready to be read back into memory using the buffer_load() function.

`buffer` — The index of the buffer to save.

`filename` — The name of the file to save as.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ к HTML5: содержимое буфера будет сохранено в качестве закодированных струн основания64 при использовании этой функции.

[Карточка темы](../Темы/Buffers.md#p-8885bdaaaa27) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_save.htm)

## buffer_save_async

`buffer_save_async(buffer, filename, offset, size)` → `Real`

**Статус** — Pure=`false`.

Эта функция сохраняет (часть) содержимое буфера в файле асинхронно, готовый к повторному зачитыванию в память с использованием любой из функций buffer_load_*.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для сохранения. |
| `filename` | `String` | Обязательный | Имя файла, чтобы сохранить как. |
| `offset` | `Real` | Обязательный | Зазор в буфере для сохранения из (в байтах). |
| `size` | `Real` | Обязательный | Размер буферной зоны для сохранения (в байтах). |

Подсказка имён компилятора — `buffer_save_async(bufferid,filename,offset,size)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function saves (part of) the contents of a buffer to a file asynchronously, ready to be read back into memory using any of the buffer_load_* functions.

`buffer` — The index of the buffer to save.

`filename` — The name of the file to save as.

`offset` — The offset within the buffer to save from (in bytes).

`size` — The size of the buffer area to save (in bytes).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ к пункту HTML5 "по умолчанию/" не добавляется автоматически, и вам, возможно, придется учесть это в вашем коде.
- ПРИМЕЧАНИЕ "по умолчанию/" не добавляется, когда резервирование буфера до абсолютного пути путем отключения системного песчаного ящика на платформах рабочего стола.
- ПРИМЕЧАНИЕ к HTML5: результаты, полученные при передаче в файл, сохраняются как закодированные строки.
- "Оборот" определяет исходное положение в буфере для экономии (в байтах), а "размер" - размер буферной зоны, которая должна быть сохранена от этой смещения и далее (также в байтах).
- Все файлы, сохраненные с помощью этой функции, будут помещены в папку "по умолчанию" (если вы не используете группу асинков, то название группы заменяет "по умолчанию").

[Карточка темы](../Темы/Buffers.md#p-30cf67ca1883) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_save_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_save_async.htm)

## buffer_save_ext

`buffer_save_ext(buffer, filename, offset, size)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция сохраняет (части) содержимое буфера в файле, готовый к считыванию в память с помощью функции buffer_load().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера для сохранения. |
| `filename` | `String` | Обязательный | Имя файла, чтобы сохранить как. |
| `offset` | `Real` | Обязательный | Зазор в буфере для сохранения из (в байтах). |
| `size` | `Real` | Обязательный | Размер буферной зоны для сохранения (в байтах). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function saves (part of) the contents of a buffer to a file, ready to be read back into memory using the buffer_load() function.

`buffer` — The index of the buffer to save.

`filename` — The name of the file to save as.

`offset` — The offset within the buffer to save from (in bytes).

`size` — The size of the buffer area to save (in bytes).

</details>

**Особенности применения**

- "Оборот" определяет исходное положение в буфере для экономии (в байтах), а "размер" - размер буферной зоны, которая должна быть сохранена от этой смещения и далее (также в байтах).
- Эта функция сохраняет часть текущего содержания буфера, хранящегося в переменном пузыре файла.

[Карточка темы](../Темы/Buffers.md#p-50ab6851c4a2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_save_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_save_ext.htm)

## buffer_seek

`buffer_seek(buffer, base, offset)` → `Real`

**Статус** — Pure=`false`.

Эта функция двигает положение буфера, устанавливая его относительно позиции начала, конца или текущего запроса (что было использовано в последний раз при чтении или записи данных). Искомое положение - это смещение (в байтах) с начала буфера, где записаны новые значения, и с места, откуда зачитываются значения. Он также автоматически перемещается, когда вы читаете или пишете в буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `base` | `Constant.SeekOffset` | Обязательный | Базовая позиция, которую нужно искать. |
| `offset` | `Real` | Обязательный | Данные о скидке. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function moves the seek position of a buffer, setting it relative to the start, end or current seek position (that which was last used when reading or writing data). The seek position is the offset (in bytes) from the start of the buffer where new values are written, and from where values are read. It also moves automatically when you read from or write to a buffer.

`buffer` — The index of the buffer to use.

`base` — The base position to seek.

`offset` — The data offset value.

</details>

**Особенности применения**

- В качестве "базового" аргумента для стремления к:

[Карточка темы](../Темы/Buffers.md#p-c77b8bc94553) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_seek.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_seek.htm)

## buffer_set_surface

`buffer_set_surface(buffer, surface, offset)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция пишет информацию от буфера к данной поверхности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `surface` | `Id.Surface` | Обязательный | Указатель используемой поверхности. |
| `offset` | `Real` | Обязательный | Данные о скидке. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function writes information from a buffer to a given surface.

`buffer` — The index of the buffer to use.

`surface` — The index of the surface to use.

`offset` — The data offset value.

</details>

**Особенности применения**

- И буфер, и поверхность должны были быть созданы раньше, и размер буфера должен быть равен или больше размера поверхности.
- Поверхность, которую вы пишете, должна иметь такой же формат, как и поверхность, написана в буфер.
- Вы можете обеспечить вычет в буфере, чтобы начать чтение.

[Карточка темы](../Темы/Buffers.md#p-439cbdb8ca23) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface.htm)

## buffer_set_surface_depth

`buffer_set_surface_depth(buffer, surface, offset)` → `Bool`

**Статус** — Pure=`false`.

Эта функция копирует данные из буфера в буфер глубины поверхности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `surface` | `Id.Surface` | Обязательный | Указатель поверхности, глубина которой может использоваться. |
| `offset` | `Real` | Обязательный | Данные о скидке. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function copies data from a buffer into a surface's depth buffer.

`buffer` — The index of the buffer to use.

`surface` — The index of the surface whose depth buffer to use.

`offset` — The data offset value.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция может быть поддержана не на всех платформах. Чтобы проверить, была ли копия успешной, вы можете проверить возвратное значение colean.
- Значения глубины в буфере должны быть типа buffer_f32 и варьироваться от 0 (представляющая ближную плоскость) до 1 (представляющая дальнюю плоскость).
- Процесс копирования прекращается, как только границы буфера или поверхности достигаются.

[Карточка темы](../Темы/Buffers.md#p-ef789b2100e5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface_depth.htm)

## buffer_set_used_size

`buffer_set_used_size(buffer, size)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет "используемый" размер данного буфера, т.е. количество байт, которые были написаны ему.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `size` | `Real` | Обязательный | Количество байтов, которые будут установлены в качестве "используемого" размера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the "used" size of the given buffer, which is the number of bytes that have been written to it. It is primarily for use within extensions.

`buffer` — The index of the buffer to use.

`size` — The number of bytes to set as the "used" size.

</details>

**Особенности применения**

- Когда вы пишете данные в буфер, GameMaker не знает, сколько буфера было заполнено кодом расширения и не может прочитать эти данные.

[Карточка темы](../Темы/Buffers.md#p-9b687133df4e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_set_used_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_set_used_size.htm)

## buffer_sha1

`buffer_sha1(buffer, offset, size)` → `String`

**Статус** — Pure=`true`.

Эта функция получает входные данные из буфера и возвращает 160 битный сборник сообщений в формате ASCII. Таким образом вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой на внешний сервер (например, с него).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `offset` | `Real` | Обязательный | Данные о скидке. |
| `size` | `Real` | Обязательный | Размер буфера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes input data from a buffer and returns a 160 bit message digest in ASCII format. In this way you can generate a secure key which can be stored and used to check the integrity of the information being sent to (or received from) an external server (for example).

`buffer` — The index of the buffer to use.

`offset` — The data offset value.

`size` — The size of the buffer.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ SHA-1 не полностью защищено и может быть разбито. Дополнительная информация приведена на этой странице.
- В криптографии SHA-1 — шифровальная функция хэшинга, разработанная Агентством национальной безопасности США и применяемая в нескольких широко используемых приложениях и протоколах, таких как популярный Git, где он используется для проверки изменений файлов.
- При применении этого метода к буферам, использующим эту функцию, необходимо указывать буфер для использования, затем значение смещения (в байтах) для того, с чего начать, а затем размер (в байтах) для региона, который должен быть ухеширован.

[Карточка темы](../Темы/Buffers.md#p-aa084b3f9d82) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_sha1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_sha1.htm)

## buffer_sizeof

`buffer_sizeof(type)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает размер (в байтах) данного типа буферных данных.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.BufferDataType` | Обязательный | Тип данных, подлежащих проверке |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the size (in bytes) of the given buffer data type.

`type` — The type of data that is to be checked

</details>

[Карточка темы](../Темы/Buffers.md#p-f9fc0d5e7d4e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_sizeof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_sizeof.htm)

## buffer_tell

`buffer_tell(buffer)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает текущее положение "проникнуть" для использования в других буферных функциях.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the current "seek" position for use in other buffer functions.

`buffer` — The index of the buffer to use.

</details>

**Особенности применения**

- Когда вы читаете или записываете данные в буфер, используя buffer_read или buffer_write функции, текущее положение "проникнуть" продвигается с помощью написанных или считываемых байтов.
- Чтобы изменить искомое значение буфера, используйте buffer_seek.

[Карточка темы](../Темы/Buffers.md#p-00f19cfb2487) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_tell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_tell.htm)

## buffer_write

`buffer_write(buffer, type, value)` → `Constant.BufferErrorType`

**Статус** — Pure=`false`.

Эта функция может использоваться для записи данных в ранее созданный буфер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, на который можно писать. |
| `type` | `Constant.BufferDataType` | Обязательный | Тип данных, которые должны быть записаны в буфер. |
| `value` | `Any` | Обязательный | Данные для записи. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to write data to a previously created buffer.

`buffer` — The index of the buffer to write to.

`type` — The type of data that is to be written to the buffer.

`value` — The data to write.

</details>

**Особенности применения**

- Функция запишет ваше значение в текущем положении буфера.
- Для определения типа данных могут использоваться следующие константы:
- Функция возвращает 0, если она успешно сработала, или одну из следующих постоянных в случае отказа:

[Карточка темы](../Темы/Buffers.md#p-a75e31b3d96e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_write.htm)
