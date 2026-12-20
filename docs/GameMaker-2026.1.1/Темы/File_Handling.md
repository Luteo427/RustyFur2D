# File Handling

[Все разделы](../Темы.md)

<a id="p-712fc4f43c20"></a>

## Binary Files

В редких ситуациях вам, возможно, понадобится прочитать данные из двоичных файлов. Эти функции могут использоваться для этой цели, хотя в целом мы рекомендуем использовать специально выделенные буферные функции для создания, сохранения и загрузки двоичных данных, а не этих функций.

Для этого существуют следующие низкоуровневые процедуры:

ПРИМЕЧАНИЕ Эти функции не работают, когда целевой модуль составляет HTML5.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/Binary_Files.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/Binary_Files.htm)

<a id="p-1cbe51ebc81e"></a>

## file_bin_close

Закрывает ранее открытый двоичный файл. Вы подаете идентификационное значение файла, возвращенное функцией file_bin_open().

[Сигнатура и параметры file_bin_close](../API/File_Handling.md#file_bin_close)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_close.htm)

<a id="p-78a05f805b9c"></a>

## file_bin_open

Эта функция откроет двоичный файл с указанным именем. Режим указывает, что можно сделать с файлом:

[Сигнатура и параметры file_bin_open](../API/File_Handling.md#file_bin_open)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_open.htm)

<a id="p-10d59d86e26c"></a>

## file_bin_position

Эта функция возвращает текущее положение в байтах, где 0 является первым положением файла с указанным идентификатором файла. Вы подаете идентификационное значение файла, возвращенное функцией file_bin_open().

[Сигнатура и параметры file_bin_position](../API/File_Handling.md#file_bin_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_position.htm)

<a id="p-4b679c306cad"></a>

## file_bin_read_byte

Эта функция возвращает байт данных из текущего положения в файле с данным идентификатором файла. Вы подаете идентификационное значение файла, возвращенное функцией file_bin_open().

[Сигнатура и параметры file_bin_read_byte](../API/File_Handling.md#file_bin_read_byte)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_read_byte.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_read_byte.htm)

<a id="p-2337cda81dd3"></a>

## file_bin_rewrite

Эта функция получает идентификатор имени файла, возвращенный функцией file_bin_open(), и затем перезаписывает файл, очищая его от всех предыдущих данных, чтобы начать запись с начала файла.

[Сигнатура и параметры file_bin_rewrite](../API/File_Handling.md#file_bin_rewrite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_rewrite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_rewrite.htm)

<a id="p-8c2ac9841c62"></a>

## file_bin_seek

Данная функция переводит текущее положение считываемого файла в указанное положение. Вы подаете идентификационное значение файла, возвращенное функцией file_bin_open(), и прикрепляете файл, переносите позицию в размер файла до записи.

[Сигнатура и параметры file_bin_seek](../API/File_Handling.md#file_bin_seek)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_seek.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_seek.htm)

<a id="p-dd2feceb5711"></a>

## file_bin_size

Эта функция возвращает размер (в байтах) файла, который был открыт для чтения и/или записи. Идентификатор файла является значением, возвращенным функцией file_bin_open().

[Сигнатура и параметры file_bin_size](../API/File_Handling.md#file_bin_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_size.htm)

<a id="p-1706cf08d41f"></a>

## file_bin_write_byte

Эта функция запишет байт данных в файл, идентифицированный идентификатором файла в текущей позиции записи. Вы подаете идентификационное значение файла, возвращенное функцией file_bin_open() и байтом данных для записи.

[Сигнатура и параметры file_bin_write_byte](../API/File_Handling.md#file_bin_write_byte)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_write_byte.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_write_byte.htm)

<a id="p-273ea33981a5"></a>

## Encoding And Hashing

При работе с внешними файлами всегда есть возможность, что конечный пользователь может открыть и изменить содержащуюся в них информацию, и таким образом изменить вашу игру. Это может привести к сломанным элементам игры или обманным очкам в режиме онлайн (например), и поэтому GameMaker предоставляет вам некоторые базовые функции кодирования, а также функции для проверки хеширования строк и файлов, чтобы убедиться, что они сохранили свою целостность до использования.

Разделы страницы — Function Reference, JSON, Base64, Hashing, CSV, ZIP Files, Encoding and Hashing Buffers.

Примечание шифрование не кодируется! базовый кодирование делает файл нечитаемым для невооруженного глаза и потребует от пользователя усилий для расшифровки, но не защищен от взлома.

ПРИМЕЧАНИЕ: Подробную информацию о том, как использовать СПОН в GameMaker году, см. в Руководстве по использованию СПОН.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/Encoding_And_Hashing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/Encoding_And_Hashing.htm)

<a id="p-c58d77314a28"></a>

## base64_decode

Эта функция преобразует строки, ранее кодированные с использованием базового 64 формата, в стандартный текст.

[Сигнатура и параметры base64_decode](../API/File_Handling.md#base64_decode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_decode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_decode.htm)

<a id="p-8d9dc0d0db62"></a>

## base64_encode

Эта функция преобразует строку в закодированную строчку базового 64.

[Сигнатура и параметры base64_encode](../API/File_Handling.md#base64_encode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_encode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_encode.htm)

<a id="p-4a9fb256e9ea"></a>

## json_decode

Эта функция расшифровывает строки JSON и преобразует её в DS Карту, готовую к использованию в GameMaker.

[Сигнатура и параметры json_decode](../API/File_Handling.md#json_decode)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_decode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_decode.htm)

<a id="p-0e4616633fa1"></a>

## json_encode

Эта функция принимает существующую DS Карту и кодирует ее содержимое как строки JSON.

[Сигнатура и параметры json_encode](../API/File_Handling.md#json_encode)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_encode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_encode.htm)

<a id="p-b85a8d5f2b1c"></a>

## json_parse

Эта функция меняет строки JSON и преобразует ее в коллекцию гнезденных массивов и струк.

[Сигнатура и параметры json_parse](../API/File_Handling.md#json_parse)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_parse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_parse.htm)

<a id="p-145960dd2994"></a>

## json_stringify

Эта функция преобразует одну struct или иерархию встроенных строк и массивов в действительную струну JSON.

[Сигнатура и параметры json_stringify](../API/File_Handling.md#json_stringify)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_stringify.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_stringify.htm)

<a id="p-fae0b69dc80c"></a>

## load_csv

Эта функция загрузит файл формата CSV и преобразует его в сетку DS, возвращая уникальное идентификационное значение для созданной сетки.

[Сигнатура и параметры load_csv](../API/File_Handling.md#load_csv)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/load_csv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/load_csv.htm)

<a id="p-83f28c39deba"></a>

## md5_file

Эта функция генерирует уникальный хэш MD5 для данного файла, который может храниться для последующего использования.

[Сигнатура и параметры md5_file](../API/File_Handling.md#md5_file)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_file.htm)

<a id="p-4b42d283a95f"></a>

## md5_string_unicode

Эта функция будет использовать входные строки Unicode (что является 16 битами для каждого символа) и возвращать 32-образные гексадекимальные хэшы MD5, которые являются уникальными для этой строки. Таким образом вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой на внешний сервер (например).

[Сигнатура и параметры md5_string_unicode](../API/File_Handling.md#md5_string_unicode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_unicode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_unicode.htm)

<a id="p-d1c7e7774abd"></a>

## md5_string_utf8

Эта функция будет использовать входные строки UTF-8 (которые имеют переменное число байтов на символ) и возвращать 32-образные гексадекимальные хэши MD5, которые являются уникальными для этой строки. Таким образом вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой (или получаемой) внешнему серверу (например).

[Сигнатура и параметры md5_string_utf8](../API/File_Handling.md#md5_string_utf8)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_utf8.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_utf8.htm)

<a id="p-a6708466c620"></a>

## sha1_file

Эта функция будет использовать файл ввода и возвращать значение хеширования в размере 160 бит в формате ASCII, уникальном для этого файла, которое будет использоваться для проверки целостности на любой более поздний срок.

[Сигнатура и параметры sha1_file](../API/File_Handling.md#sha1_file)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_file.htm)

<a id="p-9e406498b4c0"></a>

## sha1_string_unicode

Эта функция будет использовать строку Unicode и возвращать значение хеширования 160 бит в формате ASCII. Таким образом вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой на внешний сервер (например, с него).

[Сигнатура и параметры sha1_string_unicode](../API/File_Handling.md#sha1_string_unicode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_unicode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_unicode.htm)

<a id="p-48dd7dac4e2c"></a>

## sha1_string_utf8

Эта функция будет использовать входные строки UTF-8 (которые имеют переменное число байтов на символ) и возвращать значение хеширования 160 бит в формате ASCII. Таким образом вы можете создать защищенный ключ, который может храниться и использоваться для проверки целостности информации, посылаемой на внешний сервер (например, с него).

[Сигнатура и параметры sha1_string_utf8](../API/File_Handling.md#sha1_string_utf8)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_utf8.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_utf8.htm)

<a id="p-64a61466bc1d"></a>

## zip_add_file

Эта функция используется для добавления файла в файл ZIP, созданный с zip_create.

[Сигнатура и параметры zip_add_file](../API/File_Handling.md#zip_add_file)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_add_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_add_file.htm)

<a id="p-9ba753305777"></a>

## zip_create

Эта функция создает новый файл ZIP и возвращает его ссылку. Этот файл ZIP хранится в памяти, где вы можете добавить файлы, используя zip_add_file, и сохранить его на диске с использованием zip_save.

[Сигнатура и параметры zip_create](../API/File_Handling.md#zip_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_create.htm)

<a id="p-f3de30adb7f7"></a>

## zip_save

Эта функция сохраняет файл ZIP, который вы создали с zip_create к заданному файловому пути.

[Сигнатура и параметры zip_save](../API/File_Handling.md#zip_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_save.htm)

<a id="p-9d509a54028a"></a>

## zip_unzip

Эта функция откроет хранящийся файл с помощью zip и выведет его содержание из данного каталога.

[Сигнатура и параметры zip_unzip](../API/File_Handling.md#zip_unzip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip.htm)

<a id="p-9ff7d71d230f"></a>

## zip_unzip_async

Функция является асинхронным эквивалентом zip_unzip. Она ведет путь к файлу ZIP и целевому каталогу, где его нужно извлечь.

[Сигнатура и параметры zip_unzip_async](../API/File_Handling.md#zip_unzip_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip_async.htm)

<a id="p-aed3b2132c56"></a>

## File Directories

При работе с файлами будут моменты, когда вам нужно будет указать каталог, в котором хранятся файлы. GameMaker имеет некоторые особые функции и переменные, связанные с различными возможными каталогами, которые вам могут понадобиться.

Разделы страницы — Function Reference, General, Variable Reference, Paths, Other.

ПРИМЕЧАНИЕ: Вы не можете создавать или уничтожать каталоги на целях HTML5 и GX.games.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/File_Directories.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/File_Directories.htm)

<a id="p-ffc68e6f1e03"></a>

## cache_directory

Эта переменная содержит путь к каталогу кэша для вашей игры. Используйте этот каталог для хранения данных, которые не нужны для вашей игры.

На некоторых консолях, возможно, потребуется создать определенные возможности для того, чтобы это было правильным.

Это откроет файл INI в каталоге игры (создает его, если он еще не существует).

В переменной Note_Variable_Contains_Path_Including_Final_Slash хранится путь, включая последний срез.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/cache_directory.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/cache_directory.htm)

<a id="p-59113157e91d"></a>

## directory_create

Эта функция создает каталог с указанным именем в зоне сохранения.

[Сигнатура и параметры directory_create](../API/File_Handling.md#directory_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_create.htm)

<a id="p-a950f8d9623d"></a>

## directory_destroy

Эта функция удалит каталог с указанным именем в зоне сохранения.

[Сигнатура и параметры directory_destroy](../API/File_Handling.md#directory_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_destroy.htm)

<a id="p-d73e9195d5a1"></a>

## directory_exists

Эта функция возвращает true, если указанный каталог существует, или false, если он не существует. Указанное имя должно включать полный путь, а не относительный путь, и по умолчанию вы не можете получить доступ к любым каталогам вне связки игр, поскольку все игры загружены песком (более подробную информацию см. в разделе Файл Системой).

[Сигнатура и параметры directory_exists](../API/File_Handling.md#directory_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_exists.htm)

<a id="p-6599fc549c4a"></a>

## program_directory

Эта переменная содержит путь к каталогу, где хранится бегун игры (используемый). Однако это не всегда может быть полезным, особенно потому, что некоторые устройства запускают активируемый файл *.zip, так что это возвращает это место независимо от того, откуда фактически используется извлекаемый активируемый файл.

Это отличается от working_directory, где хранятся файлы игры, но по умолчанию они находятся в одном и том же месте.

Это позволит сохранить каталог, где можно запомнить, что он хранится в переменной.

Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.

В переменной Note_Variable_Contains_Path_Including_Final_Slash хранится путь, включая последний срез.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/program_directory.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/program_directory.htm)

<a id="p-e6d40e82b688"></a>

## temp_directory

Эта переменная содержит путь к временному каталогу, созданному для вашей игры каждый раз, когда она запущена.

Этот каталог будет хранить файлы и доступ к ним можно получить во время игры, но он будет удален (вместо всех файлов, которые он содержит) после закрытия игры.

Это откроет файл INI во временном каталоге игры (создание его, если он еще не существует).

В переменной Note_Variable_Contains_Path_Including_Final_Slash хранится путь, включая последний срез.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/temp_directory.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/temp_directory.htm)

<a id="p-3aa858247155"></a>

## working_directory

Эта переменная содержит путь к каталогу, где хранятся файлы игры.

В большинстве случаев это то же самое, что и program_directory, который является дорогой к бегуну (используемому) игры.

Это может быть другой каталог при проверке вашего проекта через IDE, так как файлы игры и бегун также находятся в разных местах.

При использовании этого каталога для написания файла GameMaker перенаправит его в game_save_id место, если в папке с песком не будет возможность записи в рабочий каталог (это поведение по умолчанию, которое может быть отключено только для целей настольных компьютеров).

Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.

В переменной Note_Variable_Contains_Path_Including_Final_Slash хранится путь, включая последний срез.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/working_directory.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/working_directory.htm)

<a id="p-fb2650f2373a"></a>

## File Handling

В какой-то момент, создавая игру, необходимо хранить информацию извне и иметь возможность получить эту информацию. Например, вы можете захотите хранить детали входа, или hi-score, или, возможно, прогресс игрока через ваши уровни.

Очень важно понять, что GameMaker по умолчанию загружен Sandbox, что означает, что существует ряд ограничений и незначительных осложнений при использовании функций файловой системы, которые доступны, и стоит также отметить, что файловая система будет работать несколько по-разному в зависимости от платформы, которую вы нацеливаете.

Вы можете выключить песчаный бокс на рабочих местах (Windows, acOS и Ubuntu (Linux)) из игровых опционов выбранной платформы, что означает, что вы можете сохранить и загрузить из любого места в пределах разрешения ОС.

Если вам разрешили Steam использовать их специально выделенные API в вашей игре, вы увидите, что у вас есть новый набор файловых функций.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Handling.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Handling.htm)

<a id="p-aae531a7b9ed"></a>

## File System

GameMaker имеет ряд функций, которые позволяют вам манипулировать файлами всех типов различными способами.

Разделы страницы — Function Reference, General, File Manipulation, File Find, Pathname Manipulation, File Dialogs.

Эти функции используются для получения названий файлов, которые могут использоваться для загрузки и сохранения файлов с фильтрами типа файлов.

ПРИМЕЧАНИЕ Эти функции не работают на реальных файлах. Они касаются только строк, связанных с различными элементами пути, и должны использоваться в сочетании с другими функциями файла.

ПРИМЕЧАНИЕ Эти функции - только Windows и acOS.

Эти функции могут не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком! Дополнительная информация приведена в разделе Файл Система.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/File_System.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/File_System.htm)

<a id="p-156a9c990b76"></a>

## file_attributes

Вы можете использовать эту функцию для проверки того, есть ли в данном файле все атрибуты, которые вы определяете.

[Сигнатура и параметры file_attributes](../API/File_Handling.md#file_attributes)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| fa_readonly | — | Файлы только для чтения |
| fa_hidden | — | Скрытые файлы |
| fa_sysfile | — | Системные файлы |
| fa_volumeid | — | Файлы с объемным кодом |
| fa_directory | — | Директораты |
| fa_archive | — | Архивированные файлы |
| fname | String | Название файла для проверки |
| attr | File Attribute Constant | Параметры для проверки |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_attributes.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_attributes.htm)

<a id="p-6b623d5b223c"></a>

## file_copy

Эта функция будет копировать указанный файл, давая ему новое имя, которое вы выбираете.

[Сигнатура и параметры file_copy](../API/File_Handling.md#file_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_copy.htm)

<a id="p-40a65a365665"></a>

## file_delete

Эта функция удалит указанный файл из системы. Следует отметить, что эта функция удалит только те файлы, которые GameMaker может создать и обработать: файлы INI, текстовые файлы и двоичные файлы, или файлы, сделанные для хранения игр, создали ресурсы, такие как спрайтные изображения или поверхности.

[Сигнатура и параметры file_delete](../API/File_Handling.md#file_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_delete.htm)

<a id="p-5fa913378f54"></a>

## file_exists

Эта функция возвращает true, если указанный файл существует, и false, если нет. Обратите внимание, что эта функция может использоваться только для проверки местных файлов, но не любых файлов, хранящихся на удаленном сервере.

[Сигнатура и параметры file_exists](../API/File_Handling.md#file_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_exists.htm)

<a id="p-09f4ff07eb87"></a>

## file_find_close

Эта функция должна быть вызвана после обработки файлов, открытых с помощью file_find_first и file_find_next функций, чтобы освободить память. Файл находит открытые идентификаторы в каталоге файла, и они получают минимальное количество памяти, которое (с течением времени) сходится.

[Сигнатура и параметры file_find_close](../API/File_Handling.md#file_find_close)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_close.htm)

<a id="p-8a108462f5a9"></a>

## file_find_first

Эта функция возвращает имя первого файла, который удовлетворяет маске и атрибутам, или пустую строчку ", если такой файл отсутствует.

[Сигнатура и параметры file_find_first](../API/File_Handling.md#file_find_first)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_first.htm)

<a id="p-e4f14ca0920e"></a>

## file_find_next

Эта функция возвращает имя следующего файла, который удовлетворяет ранее указанной маске и атрибутам (определяемому file_find_first), или пустую строчку ", если такой файл не существует.

[Сигнатура и параметры file_find_next](../API/File_Handling.md#file_find_next)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_next.htm)

<a id="p-68cb558b28ca"></a>

## file_rename

Эта функция переименует указанный файл с указанным именем. Функция возвратит true, если файл успешно переименован, или false в любых других обстоятельствах.

[Сигнатура и параметры file_rename](../API/File_Handling.md#file_rename)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_rename.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_rename.htm)

<a id="p-b3f1a1aed3e5"></a>

## filename_change_ext

Эта функция возвращает указанное имя файла с расширением (включая точку) изменяется на новое расширение. Используя пустую строчку как новое расширение вы можете удалить часть расширения все вместе.

[Сигнатура и параметры filename_change_ext](../API/File_Handling.md#filename_change_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_change_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_change_ext.htm)

<a id="p-1e98b6fd39ac"></a>

## filename_dir

Эта функция возвращает часть каталога указанного имени файла, которая обычно является той же траекторией, кроме последнего обратного снимка.

[Сигнатура и параметры filename_dir](../API/File_Handling.md#filename_dir)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_dir.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_dir.htm)

<a id="p-a4db1ab8f773"></a>

## filename_drive

Эта функция возвращает информацию о приводе имени файла.

[Сигнатура и параметры filename_drive](../API/File_Handling.md#filename_drive)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_drive.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_drive.htm)

<a id="p-4a90315e011e"></a>

## filename_ext

Эта функция возвращает часть расширения указанного имени файла, включая главную точку.

[Сигнатура и параметры filename_ext](../API/File_Handling.md#filename_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_ext.htm)

<a id="p-d851cffabb7d"></a>

## filename_name

Используя эту функцию, возвращает имя части указанного файла, с расширением, но без пути.

[Сигнатура и параметры filename_name](../API/File_Handling.md#filename_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_name.htm)

<a id="p-2025968e704e"></a>

## filename_path

Используя эту функцию, возвращает часть указанного файла, включая конечный обратный снимок.

[Сигнатура и параметры filename_path](../API/File_Handling.md#filename_path)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_path.htm)

<a id="p-53c42c29f06d"></a>

## get_open_filename

Эта функция открывает диалог и просит игрока открыть имя файла с данным фильтром. Фильтр имеет форму "имя1 Δmask1 Δname2 Δmask2 &amp;quot; , где маска может содержать различные параметры с полуколонной между ними, а также вы можете использовать "*" для обозначения любой строки.

[Сигнатура и параметры get_open_filename](../API/File_Handling.md#get_open_filename)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename.htm)

<a id="p-cfa6feed0f7f"></a>

## get_open_filename_ext

Эта функция открывает диалог и просит игрока открыть имя файла с данным фильтром. Фильтр имеет форму "имя1 Δmask1 Δname2 Δmask2 &amp;quot; , где маска может содержать различные параметры с полуколонной между ними, а также вы можете использовать "*" для обозначения любой строки.

[Сигнатура и параметры get_open_filename_ext](../API/File_Handling.md#get_open_filename_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename_ext.htm)

<a id="p-87ae11404a3f"></a>

## get_save_filename

Эта функция открывает диалог и просит игрока сохранить имя файла с данным фильтром.

[Сигнатура и параметры get_save_filename](../API/File_Handling.md#get_save_filename)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename.htm)

<a id="p-0a047257ce3a"></a>

## get_save_filename_ext

Эта функция открывает диалог и просит игрока сохранить имя файла с данным фильтром.

[Сигнатура и параметры get_save_filename_ext](../API/File_Handling.md#get_save_filename_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename_ext.htm)

<a id="p-4dbaa32b85bc"></a>

## INI Files

Файлы INI - маленькие, легкие файлы, совместимые с большинством платформ. Они идеально подходят для хранения небольших элементов информации, таких как предпочтения интерфейса, местные высокие оценки, уровень данных и т.д., и как таковые это отличный и простой способ начать сберегать информацию от игр.

Разделы страницы — Function Reference, Opening &amp; Closing, Reading &amp; Writing.

Все GameMaker проекты имеют файл под названием "options.ini", так что вы не можете назвать ни один файл с таким именем (вы получите неудачу UID, когда вы попытаетесь компилировать ваш проект игры).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/Ini_Files.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/Ini_Files.htm)

<a id="p-1c0e773f2d40"></a>

## ini_close

Эту функцию следует назвать как только вы зачитаете или запишите в любой открытый файл INI.

[Сигнатура и параметры ini_close](../API/File_Handling.md#ini_close)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_close.htm)

<a id="p-515e91ac1172"></a>

## ini_key_delete

С помощью функции можно удалить выбранный ключ (и его соответствующее значение) из файла ini.

[Сигнатура и параметры ini_key_delete](../API/File_Handling.md#ini_key_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_delete.htm)

<a id="p-2154fbe15298"></a>

## ini_key_exists

Эта функция проверяет, существует ли ключ в открытом ключе, и возвращает true, если это так или false иначе. Это не является необходимой проверкой для предотвращения ошибок, поскольку, когда ключ отсутствует, считывание с несуществующего ключа просто возвращает значение по умолчанию.

[Сигнатура и параметры ini_key_exists](../API/File_Handling.md#ini_key_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_exists.htm)

<a id="p-6b77187df55f"></a>

## ini_open

Эта функция открывает новый файл INI для чтения/письма, закрывая открытый файл INI, если таковой имеется.

[Сигнатура и параметры ini_open](../API/File_Handling.md#ini_open)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open.htm)

<a id="p-49cc92732588"></a>

## ini_open_from_string

Эта функция создает временный файл INI из строки и открывает его для чтения/письма. Строка должна быть правильно оформлена как файл INI (т.е. с разделами, разломами строк, ключами и значениями), в противном случае файл INI будет создан неправильно.

[Сигнатура и параметры ini_open_from_string](../API/File_Handling.md#ini_open_from_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open_from_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open_from_string.htm)

<a id="p-b1bbfe79623f"></a>

## ini_read_real

Вы можете использовать эту функцию для чтения числа из файла данных ini. Файлы Ini делятся на секции, а затем каждый раздел делится на пары ключевых значений.

[Сигнатура и параметры ini_read_real](../API/File_Handling.md#ini_read_real)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_real.htm)

<a id="p-72f0943b29ee"></a>

## ini_read_string

Вы можете использовать эту функцию для чтения строки (текста) из файла данных INI.

[Сигнатура и параметры ini_read_string](../API/File_Handling.md#ini_read_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_string.htm)

<a id="p-69a410b8912f"></a>

## ini_section_delete

С этой функцией можно удалить целый раздел файла ini, который также удалит все пары ключевых значений, которые связаны с ним.

[Сигнатура и параметры ini_section_delete](../API/File_Handling.md#ini_section_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_delete.htm)

<a id="p-ed56133f1fb1"></a>

## ini_section_exists

Эта функция проверяет, существует ли секция в открытом в настоящее время ini, и возвращает true, если это так, или false иначе. Это не является необходимой проверкой для предотвращения ошибок, поскольку, когда какой-либо секции не существует, чтение из несуществующего раздела просто возвращает значение по умолчанию, однако может быть полезно проверить, сохранил ли файл ini конкретные данные.

[Сигнатура и параметры ini_section_exists](../API/File_Handling.md#ini_section_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_exists.htm)

<a id="p-8752dfd92917"></a>

## ini_write_real

Вы можете использовать эту функцию для записи значения (число) в файл данных ini. Файлы Ini делятся на секции, а затем каждый раздел делится на пары ключей.

[Сигнатура и параметры ini_write_real](../API/File_Handling.md#ini_write_real)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_real.htm)

<a id="p-2c3478683594"></a>

## ini_write_string

Вы можете использовать эту функцию для записи строки (текста) в файл данных ini. Файлы Ini делятся на секции, а затем каждый раздел делится на пары ключевых значений.

[Сигнатура и параметры ini_write_string](../API/File_Handling.md#ini_write_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_string.htm)

<a id="p-6eb6e6ebe916"></a>

## Text Files

Текстовые файлы являются полезным способом хранения большого количества данных вне игры. Вопреки им, вы можете одновременно открыть до 32 текстовых файлов, и вы можете также прочесть и записать большие куски данных.

Существуют следующие функции, касающиеся файлов:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/Text_Files.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/Text_Files.htm)

<a id="p-908430da49d1"></a>

## file_text_close

После завершения работы с данным файлом (будь то чтение или запись на него), вы должны закрыть файл снова, используя эту функцию, или же вы рискуете потерять содержащуюся в нем информацию. Это также предотвращает утечку памяти и обеспечивает, чтобы вы никогда не превысили предел файла, открывая более 32 файлов.

[Сигнатура и параметры file_text_close](../API/File_Handling.md#file_text_close)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_close.htm)

<a id="p-f83f6db87f84"></a>

## file_text_eof

Эта функция возвращает true, когда конец данного открытого текстового файла был достигнут или false, если нет.

[Сигнатура и параметры file_text_eof](../API/File_Handling.md#file_text_eof)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eof.htm)

<a id="p-722f0c043bd6"></a>

## file_text_eoln

С помощью функции можно получить GameMaker, чтобы проверить текущий открытый файл, не закончилась ли строчка. Функция возвращает true, если конец строчки достигнут, и false иначе.

[Сигнатура и параметры file_text_eoln](../API/File_Handling.md#file_text_eoln)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eoln.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eoln.htm)

<a id="p-195af255c4c6"></a>

## file_text_open_append

Эта функция открывает текстовый файл с указанным именем файла для записи (если файл не существует, он создан), возвращая уникальный идентификатор файла, который должен храниться в переменной, как он будет использоваться для всех дальнейших действий, связанных с этим файлом. Место в файле для записи установлено в последней строке текста, который содержит файл, так что любые существующие данные не переписаны.

[Сигнатура и параметры file_text_open_append](../API/File_Handling.md#file_text_open_append)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_append.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_append.htm)

<a id="p-c7a07e49cda2"></a>

## file_text_open_from_string

Эта функция будет создавать текстовый файл из строки и открывать его для чтения, возвращая файл "идентификатор", который должен быть использован во всех дальнейших ссылках на файл для прочтения из этого файла. Обратите внимание, что этот файл является временным и читается только, и как таковой он будет удален из памяти в момент его закрытия.

[Сигнатура и параметры file_text_open_from_string](../API/File_Handling.md#file_text_open_from_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_from_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_from_string.htm)

<a id="p-7b168ff6424a"></a>

## file_text_open_read

Эта функция открывает текстовый файл с указанным именем файла только для чтения, возвращая уникальный идентификатор файла, который должен храниться в переменной, поскольку он будет использоваться для всех дальнейших действий, связанных с этим файлом.

[Сигнатура и параметры file_text_open_read](../API/File_Handling.md#file_text_open_read)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_read.htm)

<a id="p-c569d284f385"></a>

## file_text_open_write

Эта функция открывает текстовый файл с указанным именем файла только для записи (если файл не существует, он создан), возвращая уникальный идентификатор файла, который должен храниться в переменной, как он будет использоваться для всех дальнейших действий, связанных с этим файлом.

[Сигнатура и параметры file_text_open_write](../API/File_Handling.md#file_text_open_write)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_write.htm)

<a id="p-ab736891efcd"></a>

## file_text_read_real

С помощью функции можно прочесть число плавающей точки из текстового файла, и функция возвращает это значение для использования или хранения в переменной.

[Сигнатура и параметры file_text_read_real](../API/File_Handling.md#file_text_read_real)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_real.htm)

<a id="p-a490fef51b93"></a>

## file_text_read_string

С помощью функции можно прочитать строку из текстового файла и функция возвращает значение, которое будет использовано или заложено в переменную.

[Сигнатура и параметры file_text_read_string](../API/File_Handling.md#file_text_read_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_string.htm)

<a id="p-d90f7166250e"></a>

## file_text_readln

С помощью функции можно пропустить остаток текущей строки из данного открытого текстового файла и перейти к началу следующего. Функция также возвратит полную строчку как строку, что сделает простым способ прочитать полные "хижины" данных для обработки позже.

[Сигнатура и параметры file_text_readln](../API/File_Handling.md#file_text_readln)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_readln.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_readln.htm)

<a id="p-e8bf8d35439d"></a>

## file_text_write_real

С помощью функции можно написать число в ранее открытом текстовом файле. Обратите внимание, что, поскольку значение может быть записано в плавающей точке, все десятичные дроби будут записываться с помощью "." точки как сепаратор.

[Сигнатура и параметры file_text_write_real](../API/File_Handling.md#file_text_write_real)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_real.htm)

<a id="p-e7296ac71fd2"></a>

## file_text_write_string

С помощью функции можно записать строку в ранее открытый текстовый файл. Если файл уже содержит информацию, эта информация будет стерта и строка будет написана в начале файла, если только вы не открыли файл с file_text_open_append().

[Сигнатура и параметры file_text_write_string](../API/File_Handling.md#file_text_write_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_string.htm)

<a id="p-8e0a06eaceba"></a>

## file_text_writeln

С помощью функции можно записать новую строку в открытый текстовый файл. Таким образом вы можете пропустить строки или записать информацию по строчке (см. пример кода ниже).

[Сигнатура и параметры file_text_writeln](../API/File_Handling.md#file_text_writeln)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_writeln.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_writeln.htm)
