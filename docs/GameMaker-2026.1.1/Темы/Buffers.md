# Buffers

[Все разделы](../Темы.md)

<a id="p-e6d4966ba49b"></a>

## Buffers

У GameMaker есть ряд конкретных функций, связанных с созданием, модификацией и погрузкой/сбережением буфера. &amp;lt; &amp;lt; буфер &amp;gt; &amp;gt; -- это район физической памяти, используемый для временного хранения данных, когда он перемещается из одного места в другое или каким-то образом манипулируется ими.

Разделы страницы — Usage Notes, Function Reference, General, Loading &amp; Saving, Compression, Async Groups, Surfaces, Hashes &amp; Checksums, Encoding, Loading &amp; Saving Game States, Vertex Buffers.

Прежде чем пользоваться Бафферсом, просьба обратить внимание на следующие моменты:

На следующих страницах разъясняется, как буферы работают в контексте GameMaker и содержится пара примеров кодов для тех пользователей, которые не уверены в том, как их использовать:

ВАЖНИЙ, когда вы создаете буфер, ссылка на новый буфер возвращается. После уничтожения буфера мы рекомендуем установить переменную, которая содержит буферную ссылку на -1.

ПРИМЕЧАНИЕ Эти функции требуют создания буфера, который был создан ранее.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/Buffers.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/Buffers.htm)

<a id="p-823207cc80e1"></a>

## Transferring Data Between Buffers

На этой странице дается обзор того, как можно передавать данные между буферами и буферами вершин.

Разделы страницы — Stride, Buffer to Buffer, Buffer to Vertex Buffer.

На самом низком уровне буфер является прилегающим районом памяти, состоящим из байтов.

Товары, хранящиеся в буфере таким образом, что все они занимают одно и то же число байтов.

Следующие функции позволяют копировать части данных из одного буфера в другой:

TIP Вы можете использовать функцию vertex_format_get_info для получения информации о том, как данные вершины в данном формате размещены в буфере.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/Transferring_Data_Between_Buffers.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/Transferring_Data_Between_Buffers.htm)

<a id="p-c94c6a5a50af"></a>

## buffer_async_group_begin

Эта функция называется, когда вы хотите начать сберегать несколько буферов в несколько файлов (или загружать несколько буферов).

[Сигнатура и параметры buffer_async_group_begin](../API/Buffers.md#buffer_async_group_begin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_begin.htm)

<a id="p-73279c7ead69"></a>

## buffer_async_group_end

Эта функция завершает определение буферной группы асинков и начинает сохранять файлы.

[Сигнатура и параметры buffer_async_group_end](../API/Buffers.md#buffer_async_group_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_end.htm)

<a id="p-f29d8b63fd1a"></a>

## buffer_async_group_option

Эта функция устанавливает некоторые варианты для буферной группы, которые могут быть сохранены/загружены с учетом конкретных параметров платформы.

[Сигнатура и параметры buffer_async_group_option](../API/Buffers.md#buffer_async_group_option)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_option.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_async_group_option.htm)

<a id="p-721ad281464e"></a>

## buffer_base64_decode

Эта функция декодирует базовый 64 закодированную строку (созданную с помощью функции buffer_base64_encode) в новый буфер.

[Сигнатура и параметры buffer_base64_decode](../API/Buffers.md#buffer_base64_decode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode.htm)

<a id="p-d8f3a7158270"></a>

## buffer_base64_decode_ext

Эта функция декодирует базовый 64 закодированную строку (созданную с помощью функции buffer_base64_encode) в буфер.

[Сигнатура и параметры buffer_base64_decode_ext](../API/Buffers.md#buffer_base64_decode_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_base64_decode_ext.htm)

<a id="p-33d3347a4698"></a>

## buffer_base64_encode

Эта функция преобразует данные в данном буфере в закодированную строку.

[Сигнатура и параметры buffer_base64_encode](../API/Buffers.md#buffer_base64_encode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_base64_encode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_base64_encode.htm)

<a id="p-19e0ca53ac6a"></a>

## buffer_compress

Эта функция сжимает часть (или все) буфера с помощью zlib colors и возвращает новый буфер, содержащий сжатые данные.

[Сигнатура и параметры buffer_compress](../API/Buffers.md#buffer_compress)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_compress.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_compress.htm)

<a id="p-f2450f3f65fc"></a>

## buffer_copy

Эта функция копирует сегмент (или все) данных, хранящихся в одном буфере, в другой.

[Сигнатура и параметры buffer_copy](../API/Buffers.md#buffer_copy)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_copy.htm)

<a id="p-d0b25f6877f0"></a>

## buffer_copy_from_vertex_buffer

Эта функция копирует некоторые (или все) данные вершины, хранящиеся в одном буфере вершин, в ранее созданный обычный буфер.

[Сигнатура и параметры buffer_copy_from_vertex_buffer](../API/Buffers.md#buffer_copy_from_vertex_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_copy_from_vertex_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_copy_from_vertex_buffer.htm)

<a id="p-2adae1374e03"></a>

## buffer_copy_stride

Эта функция копирует определенное количество предметов из буфера источника в буфер назначения, где все предметы имеют одинаковый размер в байтах и равномерно размещаются различным числом байт в буфере источника и пункта назначения.

[Сигнатура и параметры buffer_copy_stride](../API/Buffers.md#buffer_copy_stride)

Разделы страницы — Stride, How It Works, Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_copy_stride.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_copy_stride.htm)

<a id="p-1bda95ac6fee"></a>

## buffer_crc32

Эта функция будет включать входные данные из буфера и возвращать контрольную хешию CRC32.

[Сигнатура и параметры buffer_crc32](../API/Buffers.md#buffer_crc32)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_crc32.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_crc32.htm)

<a id="p-aa0c17692cb0"></a>

## buffer_create

Эта функция создает новый буфер и возвращает его.

[Сигнатура и параметры buffer_create](../API/Buffers.md#buffer_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_create.htm)

<a id="p-b515461aff3c"></a>

## buffer_create_from_vertex_buffer

Эта функция распределяет часть памяти в качестве буфера в вашей игре, заполненного данными из ранее созданного буфера вершин.

[Сигнатура и параметры buffer_create_from_vertex_buffer](../API/Buffers.md#buffer_create_from_vertex_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer.htm)

<a id="p-35c4e8c72f4a"></a>

## buffer_create_from_vertex_buffer_ext

Эта функция распределяет часть памяти в качестве буфера в вашей игре и заполняет ее вершинными данными целого ряда вершин ранее созданного буфера вершин.

[Сигнатура и параметры buffer_create_from_vertex_buffer_ext](../API/Buffers.md#buffer_create_from_vertex_buffer_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_create_from_vertex_buffer_ext.htm)

<a id="p-1f9ba6964351"></a>

## buffer_decompress

Эта функция возвращает новый буфер с декомпрессированными данными буфера, который хранит данные с помощью zlib color.

[Сигнатура и параметры buffer_decompress](../API/Buffers.md#buffer_decompress)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_decompress.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_decompress.htm)

<a id="p-5fc3b0ba53bf"></a>

## buffer_delete

Эта функция удаляет буфер, ранее созданный с использованием buffer_create из памяти, высвобождая ресурсы, используемые для его создания, и удаляя любые данные, которые она может в настоящее время содержать.

[Сигнатура и параметры buffer_delete](../API/Buffers.md#buffer_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_delete.htm)

<a id="p-d40da1a458fe"></a>

## buffer_exists

Эта функция проверяет, существует ли данный буфер в памяти или нет. Если он существует, функция возвращается true, а в противном случае он возвращает false.

[Сигнатура и параметры buffer_exists](../API/Buffers.md#buffer_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_exists.htm)

<a id="p-fefdfabcb236"></a>

## buffer_fill

Эта функция заполняет ранее созданный буфер данным типом и значением.

[Сигнатура и параметры buffer_fill](../API/Buffers.md#buffer_fill)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_fill.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_fill.htm)

<a id="p-d519b0496d1e"></a>

## buffer_get_address

Эта функция получает указатель на сырой, согласованный буферный адрес.

[Сигнатура и параметры buffer_get_address](../API/Buffers.md#buffer_get_address)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_address.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_address.htm)

<a id="p-a61c86fc9d40"></a>

## buffer_get_alignment

Эта функция получает байт-регулирование данного буфера.

[Сигнатура и параметры buffer_get_alignment](../API/Buffers.md#buffer_get_alignment)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_alignment.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_alignment.htm)

<a id="p-032d6d6aa863"></a>

## buffer_get_size

Эта функция получает размер в байтах данного буфера.

[Сигнатура и параметры buffer_get_size](../API/Buffers.md#buffer_get_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_size.htm)

<a id="p-e5c66f2348c8"></a>

## buffer_get_surface

Эта функция пишет информацию с поверхности на данный буфер.

[Сигнатура и параметры buffer_get_surface](../API/Buffers.md#buffer_get_surface)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface.htm)

<a id="p-a7da50b145ad"></a>

## buffer_get_surface_depth

Эта функция копирует данные с буфера глубины поверхности в Buffer.

[Сигнатура и параметры buffer_get_surface_depth](../API/Buffers.md#buffer_get_surface_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_surface_depth.htm)

<a id="p-7710d9a2f182"></a>

## buffer_get_type

Эта функция возвращает тип данного буфера.

[Сигнатура и параметры buffer_get_type](../API/Buffers.md#buffer_get_type)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_type.htm)

<a id="p-f761f7ecc415"></a>

## buffer_get_used_size

Эта функция возвращает использованный размер данного буфера.

[Сигнатура и параметры buffer_get_used_size](../API/Buffers.md#buffer_get_used_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_get_used_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_get_used_size.htm)

<a id="p-5cccee3cb3f1"></a>

## buffer_load

Эта функция загружает буфер, который ранее был сохранен с помощью buffer_save функций, а также любые включенные файлы или другие файлы, хранящиеся снаружи.

[Сигнатура и параметры buffer_load](../API/Buffers.md#buffer_load)

Разделы страницы — Platform-specific notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load.htm)

<a id="p-fa5d4dc07cf2"></a>

## buffer_load_async

Эта функция загружает файл, который вы создали ранее с использованием функции buffer_save (или любой другой функции для сохранения буферов) в буфер.

[Сигнатура и параметры buffer_load_async](../API/Buffers.md#buffer_load_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load_async.htm)

<a id="p-9d793ca9c3cc"></a>

## buffer_load_ext

Эта функция загружает данные буфера, которые ранее были сохранены с использованием функции buffer_save и связанных с ней функций, в существующий буфер.

[Сигнатура и параметры buffer_load_ext](../API/Buffers.md#buffer_load_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load_ext.htm)

<a id="p-d743bc2f282d"></a>

## buffer_load_partial

Эта функция загружает некоторые из данных буфера, которые ранее были сохранены с использованием функций buffer_save, в существующий буфер.

[Сигнатура и параметры buffer_load_partial](../API/Buffers.md#buffer_load_partial)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_load_partial.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_load_partial.htm)

<a id="p-1d7d619ea822"></a>

## buffer_md5

Эта функция берет входные данные из (части) данного буфера и возвращает 32-образную гексадековую хэшу MD5, которая является уникальной для этих данных. Таким образом, вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой на внешний сервер (например, с него).

[Сигнатура и параметры buffer_md5](../API/Buffers.md#buffer_md5)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_md5.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_md5.htm)

<a id="p-776b9d4cc9f9"></a>

## buffer_peek

Функция buffer_peek содержит данные определенного типа из данного буфера в произвольном положении смещения (в байтах).

[Сигнатура и параметры buffer_peek](../API/Buffers.md#buffer_peek)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_peek.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_peek.htm)

<a id="p-c17e9b2a401b"></a>

## buffer_poke

С помощью функции можно записать данные в буфер при заданной перестановке, не меняя позицию запроса. Это отличается от buffer_write, где используется текущее положение поиска как зачет и авансирование, которое с написанное количество байтов.

[Сигнатура и параметры buffer_poke](../API/Buffers.md#buffer_poke)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_poke.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_poke.htm)

<a id="p-3d433c1385b3"></a>

## buffer_read

Эта функция показывает кусок данных данного типа из данного буфера в текущем положении буфера поиска.

[Сигнатура и параметры buffer_read](../API/Buffers.md#buffer_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_read.htm)

<a id="p-c20a8e082543"></a>

## buffer_resize

Эта функция умножает данный буфер на размер (в байтах), который вы определяете.

[Сигнатура и параметры buffer_resize](../API/Buffers.md#buffer_resize)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_resize.htm)

<a id="p-8885bdaaaa27"></a>

## buffer_save

Эта функция сохраняет содержимое буфера в файле, готовый к повторному зачитыванию в память с помощью функции buffer_load.

[Сигнатура и параметры buffer_save](../API/Buffers.md#buffer_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_save.htm)

<a id="p-30cf67ca1883"></a>

## buffer_save_async

Эта функция сохраняет (части) содержимое буфера в файле асинхронно, готовый к повторному зачитыванию в память с использованием любой из функций buffer_load_*. Это сохранит в game_save_id место, когда будет указан относительный путь.

[Сигнатура и параметры buffer_save_async](../API/Buffers.md#buffer_save_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_save_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_save_async.htm)

<a id="p-50ab6851c4a2"></a>

## buffer_save_ext

Эта функция сохраняет (часть) содержимое буфера в файле, готовый для повторного прочтения с помощью функции buffer_load. Это сохранит в game_save_id место при указании относительного пути.

[Сигнатура и параметры buffer_save_ext](../API/Buffers.md#buffer_save_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_save_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_save_ext.htm)

<a id="p-c77b8bc94553"></a>

## buffer_seek

Эта функция двигает положение буфера, нанося его относительно положения начала, конца или текущего запроса (которое использовалось в последний раз при чтении или записи данных).

[Сигнатура и параметры buffer_seek](../API/Buffers.md#buffer_seek)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_seek.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_seek.htm)

<a id="p-439cbdb8ca23"></a>

## buffer_set_surface

Эта функция пишет информацию от буфера к данной поверхности.

[Сигнатура и параметры buffer_set_surface](../API/Buffers.md#buffer_set_surface)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface.htm)

<a id="p-ef789b2100e5"></a>

## buffer_set_surface_depth

Эта функция копирует данные из Buffer в буфер глубины поверхности.

[Сигнатура и параметры buffer_set_surface_depth](../API/Buffers.md#buffer_set_surface_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_set_surface_depth.htm)

<a id="p-9b687133df4e"></a>

## buffer_set_used_size

Эта функция определяет "используемый" размер данного буфера, т.е. количество байт, которые были написаны ему.

[Сигнатура и параметры buffer_set_used_size](../API/Buffers.md#buffer_set_used_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_set_used_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_set_used_size.htm)

<a id="p-aa084b3f9d82"></a>

## buffer_sha1

Эта функция получает входные данные из буфера и возвращает 160 битный сборник сообщений в формате ASCII. Таким образом вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой на внешний сервер (например, с него).

[Сигнатура и параметры buffer_sha1](../API/Buffers.md#buffer_sha1)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_sha1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_sha1.htm)

<a id="p-f9fc0d5e7d4e"></a>

## buffer_sizeof

Эта функция возвращает размер (в байтах) данного типа данных Buffer (перечислено здесь).

[Сигнатура и параметры buffer_sizeof](../API/Buffers.md#buffer_sizeof)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_sizeof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_sizeof.htm)

<a id="p-00f19cfb2487"></a>

## buffer_tell

Эта функция получает текущее положение "проникнуть" для использования в других буферных функциях.

[Сигнатура и параметры buffer_tell](../API/Buffers.md#buffer_tell)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_tell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_tell.htm)

<a id="p-a75e31b3d96e"></a>

## buffer_write

Эта функция может использоваться для записи данных в ранее созданный буфер. Данные, которые вы напишите, должны согласовываться с аргументом "типа", что означает, что вы не можете попытаться записать строки как неподписанное 16 бит целое, например.

[Сигнатура и параметры buffer_write](../API/Buffers.md#buffer_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Buffers/buffer_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Buffers/buffer_write.htm)
