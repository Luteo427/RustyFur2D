# File Handling

[Алфавитный указатель](../Функции.md)

## base64_decode

`base64_decode(string)` → `String`

**Статус** — Pure=`true`.

Эта функция преобразует строки, ранее кодированные с использованием базового 64 формата, в стандартный текст.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка для расшифровки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will convert a string encoded previously using base64 format into standard text.

`string` — The string to decode.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для преобразования строки основания64 в спрайт, используйте sprite_add.
- Base64 — широко используемый кодирующий механизм, который часто используется для любого средства, которое нужно хранить или передавать через Интернет в качестве текста и делает вывод нечитаемым для человеческого глаза.

[Карточка темы](../Темы/File_Handling.md#p-c58d77314a28) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_decode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_decode.htm)

## base64_encode

`base64_encode(string)` → `String`

**Статус** — Pure=`true`.

Эта функция преобразует строку в закодированную строчку базового 64.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка для кодирования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will convert a string into a base64 format encoded string.

`string` — The string to encode.

</details>

**Особенности применения**

- Base64 — широко используемый кодирующий механизм, который часто используется для любого средства, которое нужно хранить или передавать через Интернет в качестве текста и делает вывод нечитаемым для человеческого глаза.

[Карточка темы](../Темы/File_Handling.md#p-8d9dc0d0db62) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_encode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/base64_encode.htm)

## directory_create

`directory_create(dname)` → `Bool`

**Статус** — Pure=`false`.

Эта функция создаст каталог с указанным именем в зоне сохранения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dname` | `String` | Обязательный | Название каталога для создания. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a directory with the given name in the save area.

`dname` — The name of the directory to create.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать на HTML5 или GX.games, поскольку вы не можете создать или удалить каталоги в локальном браузере.
- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Это проверит, существует ли указанный каталог в местной папке данных, и если нет, то создаст его для вас.

[Карточка темы](../Темы/File_Handling.md#p-59113157e91d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_create.htm)

## directory_destroy

`directory_destroy(dname)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удалит каталог с указанным именем в зоне сохранения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dname` | `String` | Обязательный | Название каталога, который нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove a directory with the given name in the save area.

`dname` — The name of the directory to remove.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать на HTML5 или GX.games, поскольку вы не можете создать или удалить каталоги в локальном браузере.
- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Это проверит, существует ли указанный каталог в местной папке данных, и если он существует, то будет удален.

[Карточка темы](../Темы/File_Handling.md#p-a950f8d9623d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_destroy.htm)

## directory_exists

`directory_exists(dname)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если указанный каталог существует, или false, если он не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dname` | `String` | Обязательный | Название каталога, который нужно искать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the indicated directory exists or false if it does not.

`dname` — The name of the directory to look for.

</details>

**Особенности применения**

- Это проверит, существует ли указанный каталог, затем, если он существует, пойдёт туда и вернет первый найденный файл "только прочитай".

[Карточка темы](../Темы/File_Handling.md#p-d73e9195d5a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_Directories/directory_exists.htm)

## file_attributes

`file_attributes(fname, attr)` → `Bool`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для проверки того, есть ли в данном файле все атрибуты, которые вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла, чтобы проверить. |
| `attr` | `Constant.FileAttribute` | Обязательный | На какие атрибуты нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check if the given file has all the attributes that you specify.

`fname` — The name of the file to check.

`attr` — The attributes to check for.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это только функция Windows.
- Для проверки типа файлов вы можете сложить следующие константы:
- Это позволит проверить файл, скрыт ли он или нет, и если нет, то удалить.

[Карточка темы](../Темы/File_Handling.md#p-156a9c990b76) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_attributes.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_attributes.htm)

## file_bin_close

`file_bin_close(binfile)` → `Undefined`

**Статус** — Pure=`false`.

Закрывает ранее открытый двоичный файл.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `binfile` | `Id.BinaryFile` | Обязательный | Идентификатор файла, который должен закрыться. |

Подсказка имён компилятора — `file_bin_close(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Closes a previously opened binary file.

`binfile` — The ID of the file to close.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эти функции не работают, когда целевой модуль составляет HTML5.
- Функция будет возвращена true, если операция была успешной, однако, если не удалось закрыть файл или когда файл был впервые открыт, это будет возвращено false.
- Это откроет файл из того же каталога, что и игра, и присвоит его индекс переменной "file".

[Карточка темы](../Темы/File_Handling.md#p-1cbe51ebc81e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_close.htm)

## file_bin_open

`file_bin_open(fname, mode)` → `Id.BinaryFile`

**Статус** — Pure=`false`.

Эта функция откроет двоичный файл с указанным именем.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла, которое можно прочитать. |
| `mode` | `Real` | Обязательный | индикатор того, что можно сделать с файлом. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will open the binary file with the indicated name.

`fname` — The name of the file to read from.

`mode` — the indicator of what can be done with the file.

</details>

**Особенности применения**

- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- ПРИМЕЧАНИЕ Эти функции не работают, когда целевой модуль составляет HTML5.
- Когда файл не существует, он создается, и функция возвращает идентификатор файла, который должен использоваться в других функциях.
- В случае ошибки функция возвращается -1.

[Карточка темы](../Темы/File_Handling.md#p-78a05f805b9c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_open.htm)

## file_bin_position

`file_bin_position(binfile)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение в байтах файла с указанным идентификатором файла, где 0 является первым.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `binfile` | `Id.BinaryFile` | Обязательный | Идентификатор файла, чтобы получить позицию. |

Подсказка имён компилятора — `file_bin_position(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current position in bytes of the file with the given file id, where 0 is the first position..

`binfile` — The ID of the file to get the position in.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эти функции не работают, когда целевой модуль составляет HTML5.
- Это позволит сохранить нынешнее положение в переменной "'".

[Карточка темы](../Темы/File_Handling.md#p-10d59d86e26c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_position.htm)

## file_bin_read_byte

`file_bin_read_byte(binfile)` → `Real`

**Статус** — Pure=`false`.

Эта функция возвращает байт данных из текущего положения в файле с данным идентификатором файла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `binfile` | `Id.BinaryFile` | Обязательный | Идентификатор файла, чтобы получить данные. |

Подсказка имён компилятора — `file_bin_read_byte(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return a byte of data from the current position within the file with the given file ID.

`binfile` — The ID of the file to get the data from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эти функции не работают, когда целевой модуль составляет HTML5.
- Это откроет файл из того же каталога, что и в игре, и получит байт данных из него, прежде чем снова закрыть его.

[Карточка темы](../Темы/File_Handling.md#p-4b679c306cad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_read_byte.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_read_byte.htm)

## file_bin_rewrite

`file_bin_rewrite(binfile)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция получает идентификатор имени файла, возвращенный функцией file_bin_open(), и затем перезаписывает файл, очищая его от всех предыдущих данных, чтобы начать запись с начала файла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `binfile` | `Id.BinaryFile` | Обязательный | Идентификатор файла для перезаписи. |

Подсказка имён компилятора — `file_bin_rewrite(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes the filename handle as returned by the function file_bin_open() and then rewrites the file, clearing it of all previous data to start writing from the beginning of the file.

`binfile` — The ID of the file to rewrite.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эти функции не работают, когда целевой модуль составляет HTML5.
- Это откроет файл из того же каталога, что и игра, и присвоит его индекс переменной "file".

[Карточка темы](../Темы/File_Handling.md#p-2337cda81dd3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_rewrite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_rewrite.htm)

## file_bin_seek

`file_bin_seek(binfile, pos)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция переводится в указанное положение в файле.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `binfile` | `Id.BinaryFile` | Обязательный | Идентификатор файла, который можно прочитать. |
| `pos` | `Real` | Обязательный | Место в файле, куда можно переехать. |

Подсказка имён компилятора — `file_bin_seek(file,pos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function moves the current read position within the file to the indicated position.

`binfile` — The ID of the file to read from.

`pos` — The position in the file to move to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эти функции не работают, когда целевой модуль составляет HTML5.
- Это откроет файл из того же каталога, что и игра, и присвоит его индекс переменной "file", затем получит размер файла и установит следующую позицию записи на этот размер.

[Карточка темы](../Темы/File_Handling.md#p-8c2ac9841c62) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_seek.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_seek.htm)

## file_bin_size

`file_bin_size(binfile)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает размер (в байтах) файла, который был открыт для чтения и/или записи.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `binfile` | `Id.BinaryFile` | Обязательный | Идентификатор файла, чтобы получить размер. |

Подсказка имён компилятора — `file_bin_size(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the size (in bytes) of a file that has been opened for reading and/or writing.

`binfile` — The ID of the file to get the size of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эти функции не работают, когда целевой модуль составляет HTML5.
- Это откроет файл из местного каталога игры и присвоит его индекс переменной "file".

[Карточка темы](../Темы/File_Handling.md#p-dd2feceb5711) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_size.htm)

## file_bin_write_byte

`file_bin_write_byte(binfile, byte)` → `Real`

**Статус** — Pure=`false`.

Эта функция будет записывать байт данных в файл, идентифицированный идентификатором файла в текущем положении записи.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `binfile` | `Id.BinaryFile` | Обязательный | Идентификатор файла, которому нужно писать. |
| `byte` | `Real` | Обязательный | Данные для записи. |

Подсказка имён компилятора — `file_bin_write_byte(file,byte)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will write a byte of data to the file identified by the file ID at the current write position.

`binfile` — The ID of the file to write to.

`byte` — The data to write.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эти функции не работают, когда целевой модуль составляет HTML5.
- Это напишет байт в выбранный файл.

[Карточка темы](../Темы/File_Handling.md#p-1706cf08d41f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_write_byte.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Binary_Files/file_bin_write_byte.htm)

## file_copy

`file_copy(fname, newname)` → `Real`

**Статус** — Pure=`false`.

Эта функция будет копировать указанный файл, давая ему новое имя, которое вы выбираете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла для копирования. |
| `newname` | `String` | Обязательный | Имя нового, копированного файла. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will copy the specified file, giving it the new name that you choose.

`fname` — The name of the file to copy.

`newname` — The name of the new, copied, file.

</details>

**Особенности применения**

- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Если вы копируете файл на Android из области Встроенных Файлов (которая будет внутри вашего APK), то сначала он будет копировать в память, так что знайте, что копирование очень больших файлов с APK может привести к тому, что у устройств закончилась память.
- Функция не сработает, если новый файл уже существует.
- Это будет проверять файл, и если он существует, то копируется.

[Карточка темы](../Темы/File_Handling.md#p-6b623d5b223c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_copy.htm)

## file_delete

`file_delete(fname)` → `Bool`

**Статус** — Pure=`false`.

Эта функция удаляет указанный файл из системы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Название файла, которое следует удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will delete the specified file from the system.

`fname` — The name of the file to delete.

</details>

**Особенности применения**

- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Это будет проверять файл, и если он существует, то удаляется.

[Карточка темы](../Темы/File_Handling.md#p-40a65a365665) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_delete.htm)

## file_exists

`file_exists(fname)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, если указанный файл существует, и false, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла, чтобы проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the specified file exists and false if it does not.

`fname` — The name of the file to check for.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ к документу HTML.5: Некоторые веб-прицепы могут иметь меры безопасности, которые делают эту функцию ненадежной (например, возврат true в случае отсутствия файла), поэтому это должно быть учтено и испытано до окончательного использования.
- Это позволит проверить файл, и если он существует, то он открыт для чтения.

[Карточка темы](../Темы/File_Handling.md#p-5fa913378f54) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_exists.htm)

## file_find_close

`file_find_close()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция должна быть включена после обработки файлов, открытых с помощью функций file_find_first() и file_find_next() для свободного сохранения памяти.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function must be called after handling files opened using file_find_first() and file_find_next() functions to free memory.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать над целевыми показателями HTML5 и GX.games.
- Этот код проверяет, существует ли указанный каталог и если он существует, отправляется туда и возвращает первый найденный файл «только для чтения».
- Вы можете найти любое количество файлов с помощью временной петли:

[Карточка темы](../Темы/File_Handling.md#p-09f4ff07eb87) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_close.htm)

## file_find_first

`file_find_first(mask, attr)` → `String`

**Статус** — Pure=`false`.

Эта функция возвращает имя первого файла, который удовлетворяет маске и атрибутам, или пустую строки, если такой файл отсутствует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `mask` | `String` | Обязательный | Маска, которую нужно использовать для поиска. |
| `attr` | `Constant.FileAttribute` | Обязательный | Специфический атрибут файла, который нужно искать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the name of the first file that satisfies the mask and attributes, or an empty string if no such file exists.

`mask` — The mask to use for searching.

`attr` — The specific file attribute to look for.

</details>

**Особенности применения**

- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- ПРИМЕЧАНИЕ Эта функция не будет работать над целевыми показателями HTML5 и GX.games.
- Маска может содержать тропу с дикими картами, например C:/temp/*.doc.
- Атрибуты дают дополнительные файлы, которые вы хотите увидеть, так что обычные файлы всегда возвращаются, когда они удовлетворяют маску.
- Атрибуты могут использоваться только в Windows.

[Карточка темы](../Темы/File_Handling.md#p-8a108462f5a9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_first.htm)

## file_find_next

`file_find_next()` → `String`

**Статус** — Pure=`false`.

Эта функция возвращает имя следующего файла, который удовлетворяет ранее указанной маске и атрибутам (определяемому file_find_first), или пустую строки, если такой файл отсутствует.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the name of the next file that satisfies the previously given mask and the attributes (defined by file_find_first), or an empty string if no such file exists.

</details>

**Особенности применения**

- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- ПРИМЕЧАНИЕ Эта функция не будет работать над целевыми показателями HTML5 и GX.games.
- Этот код проверяет, существует ли указанный каталог и если он существует, отправляется туда и возвращает первый найденный файл «только для чтения».
- Вы можете найти любое количество файлов с помощью временной петли:

[Карточка темы](../Темы/File_Handling.md#p-e4f14ca0920e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_find_next.htm)

## file_rename

`file_rename(oldname, newname)` → `Bool`

**Статус** — Pure=`false`.

Эта функция переименует указанный файл в указанное имя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `oldname` | `String` | Обязательный | Название файла, которое нужно изменить. |
| `newname` | `String` | Обязательный | Новое имя, чтобы дать файл. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will rename the specified file with the specified name.

`oldname` — The name of the file to change.

`newname` — The new name to give the file.

</details>

**Особенности применения**

- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Это будет проверять файл, и если он существует, то он будет переименован.

[Карточка темы](../Темы/File_Handling.md#p-68cb558b28ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/file_rename.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/file_rename.htm)

## file_text_close

`file_text_close(fileid)` → `Undefined`

**Статус** — Pure=`false`.

После завершения работы с данным файлом (будь то чтение или запись на него), вы должны закрыть файл снова, используя эту функцию, или же вы рискуете потерять содержащуюся в нем информацию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла закрывается. |

Подсказка имён компилятора — `file_text_close(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Once you have finished working with a given file (whether reading from it or writing to it), you must close the file again using this function, or else you risk losing the information contained within.

`fileid` — The id of the file to close.

</details>

**Особенности применения**

- Функция будет возвращена true, если операция была успешной, однако, если не удалось закрыть файл или когда файл был впервые открыт, это будет возвращено false.

[Карточка темы](../Темы/File_Handling.md#p-908430da49d1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_close.htm)

## file_text_eof

`file_text_eof(fileid)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, когда конец данного открытого текстового файла был достигнут или false, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла, который нужно проверить. |

Подсказка имён компилятора — `file_text_eof(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns true when the end of a given opened text file has been reached or false if not.

`fileid` — The id of the file to check.

</details>

[Карточка темы](../Темы/File_Handling.md#p-f83f6db87f84) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eof.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eof.htm)

## file_text_eoln

`file_text_eoln(fileid)` → `Bool`

**Статус** — Pure=`false`.

С помощью функции можно получить GameMaker, чтобы проверить текущий открытый файл, не закончилась ли строчка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла, который нужно проверить. |

Подсказка имён компилятора — `file_text_eoln(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get GameMaker to check the currently opened file to see if the line being read has finished.

`fileid` — The id of the file to check.

</details>

[Карточка темы](../Темы/File_Handling.md#p-722f0c043bd6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eoln.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_eoln.htm)

## file_text_open_append

`file_text_open_append(fname)` → `Id.TextFile`

**Статус** — Pure=`false`.

Эта функция открывает текстовый файл с указанным именем файла для записи (если файл не существует, он создан), возвращая уникальный идентификатор файла, который должен храниться в переменной, как он будет использоваться для всех дальнейших действий, связанных с этим файлом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла, к которому следует приобщить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens the text file with the indicated filename for writing (if the file does not exist, it is created), returning the unique id of the file that which should be stored in a variable as it will be used for all further actions to do with that file.

`fname` — The name of the file to append to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы можете открыть только 32 файла в любой момент. Вы должны также закрыть файлы, когда они будут записаны, и освободить память, связанную с файлом.
- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Это откроет "сохранить.txt" из того же каталога, что и игра, и хранит идентификатор файла в переменной "file".

[Карточка темы](../Темы/File_Handling.md#p-195af255c4c6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_append.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_append.htm)

## file_text_open_from_string

`file_text_open_from_string(string)` → `Id.TextFile`

**Статус** — Pure=`false`.

Эта функция будет создавать текстовый файл из строки и открывать его для чтения, возвращая файл "идентификатор", который должен использоваться во всех дальнейших ссылках на файл функции для чтения из этого файла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, из которой создаётся файл. |

Подсказка имён компилятора — `file_text_open_from_string(content)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a text file from a string and open it for reading, returning the file "handle" that should be used in all further file function calls to read from this file.

`string` — The string to create the file from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы можете открыть только 32 файла в любой момент. Вы должны также закрыть файлы, когда они будут записаны, и освободить память, связанную с файлом.
- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.

[Карточка темы](../Темы/File_Handling.md#p-c7a07e49cda2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_from_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_from_string.htm)

## file_text_open_read

`file_text_open_read(fname)` → `Id.TextFile`

**Статус** — Pure=`false`.

Эта функция открывает текстовый файл с указанным именем файла только для чтения, возвращая уникальный идентификатор файла, который должен храниться в переменной, поскольку он будет использоваться для всех дальнейших действий, связанных с этим файлом. Если файл не существует, то функция возвращает значение -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла, которое можно прочитать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens the text file with the indicated filename for reading only, returning the unique id of the file that which should be stored in a variable as it will be used for all further actions to do with that file. If the file does not exists then the function will return the value -1.

`fname` — The name of the file to read from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы можете открыть только 32 файла в любой момент. Вы должны также закрыть файлы, когда они будут записаны, и освободить память, связанную с файлом.
- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Это откроет "уровень.txt" из того же каталога, что и в игре, и сохранит идентификатор файла в переменной "file".

[Карточка темы](../Темы/File_Handling.md#p-7b168ff6424a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_read.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_read.htm)

## file_text_open_write

`file_text_open_write(fname)` → `Id.TextFile`

**Статус** — Pure=`false`.

Эта функция открывает текстовый файл с указанным именем файла только для записи (если файл не существует, он создан), возвращая уникальный идентификатор файла, который должен храниться в переменной, как он будет использоваться для всех дальнейших действий, связанных с этим файлом. Обратите внимание, что если файл не может быть создан (например, из-за незаконного имени файла), функция будет возвращена -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла, которому нужно писать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens the text file with the indicated filename for writing only (if the file does not exist, it is created), returning the unique id of the file that which should be stored in a variable as it will be used for all further actions to do with that file. Note that if the file can't be created (because of an illegal filename, for example) the function will return -1.

`fname` — The name of the file to write to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы можете открыть только 32 файла в любой момент. Вы должны также закрыть файлы, когда они будут записаны, и освободить память, связанную с файлом.
- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Если файл уже существует, использование этой функции приведет к его перезаписи при сохранении данных.

[Карточка темы](../Темы/File_Handling.md#p-c569d284f385) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_write.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_open_write.htm)

## file_text_read_real

`file_text_read_real(fileid)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно прочесть число плавающей точки из текстового файла, и функция возвращает это значение для использования или хранения в переменной.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла, из которого можно прочитать. |

Подсказка имён компилятора — `file_text_read_real(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can read a real number value from a text file and the function returns that value to be used or stored in a variable.

`fileid` — The id of the file to read from.

</details>

[Карточка темы](../Темы/File_Handling.md#p-ab736891efcd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_real.htm)

## file_text_read_string

`file_text_read_string(fileid)` → `String`

**Статус** — Pure=`false`.

С помощью функции можно прочитать строку из текстового файла и функция возвращает значение, которое будет использовано или заложено в переменную.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла, из которого можно прочитать. |

Подсказка имён компилятора — `file_text_read_string(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can read a string from a text file and the function returns that value to be used or stored in a variable.

`fileid` — The id of the file to read from.

</details>

[Карточка темы](../Темы/File_Handling.md#p-a490fef51b93) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_read_string.htm)

## file_text_readln

`file_text_readln(fileid)` → `String`

**Статус** — Pure=`false`.

С помощью функции можно пропустить остаток текущей строки из данного открытого текстового файла и перейти к началу следующего. Функция также возвратит полную строчку как строку, что сделает простым способ прочитать полные "хижины" данных для обработки позже.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла, из которого можно прочитать. |

Подсказка имён компилятора — `file_text_readln(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can skip the remainder of the current line from a given opened text file and move to the start of the next one. The function will also return the full line as a string, making it an easy way to read complete "chunks" of data for parsing later.

`fileid` — The id of the file to read from.

</details>

[Карточка темы](../Темы/File_Handling.md#p-d90f7166250e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_readln.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_readln.htm)

## file_text_write_real

`file_text_write_real(fileid, val)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно написать число в ранее открытом текстовом файле. Обратите внимание, что, поскольку значение может быть записано в плавающей точке, все десятичные дроби будут записываться с помощью "." точки как сепаратор.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла для редактирования. |
| `val` | `Real` | Обязательный | Реальная ценность, чтобы записать в файл. |

Подсказка имён компилятора — `file_text_write_real(file,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can write a number to the previously opened text file. Note that as the value to be written can be a real number, all decimals will be written with a "." point as separator.

`fileid` — The id of the file to edit.

`val` — The real value to write to the file.

</details>

**Особенности применения**

- Важно отметить, что при записи очень больших чисел в текстовый файл с использованием этой функции он может быть переведен в стандартный упрощенный формат, такой как "66624e+003", который не может быть снят обратно в GameMaker правильно.

[Карточка темы](../Темы/File_Handling.md#p-e8bf8d35439d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_real.htm)

## file_text_write_string

`file_text_write_string(fileid, str)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно написать строки в ранее открытый текстовый файл.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла для редактирования. |
| `str` | `String` | Обязательный | Строка, чтобы записать в файл. |

Подсказка имён компилятора — `file_text_write_string(file,str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can write a string to a previously opened text file.

`fileid` — The id of the file to edit.

`str` — The string to write to the file.

</details>

[Карточка темы](../Темы/File_Handling.md#p-e7296ac71fd2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_write_string.htm)

## file_text_writeln

`file_text_writeln(fileid)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно записать новую строку в открытый текстовый файл. Таким образом вы можете пропустить строки или записать информацию по строчке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fileid` | `Id.TextFile` | Обязательный | Идентификатор файла для редактирования. |

Подсказка имён компилятора — `file_text_writeln(file)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can write a new line to an opened text file. In this way you can skip lines or write information on a line by line basis.

`fileid` — The id of the file to edit.

</details>

[Карточка темы](../Темы/File_Handling.md#p-8e0a06eaceba) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_writeln.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Text_Files/file_text_writeln.htm)

## filename_change_ext

`filename_change_ext(fname, newext)` → `String`

**Статус** — Pure=`false`.

Эта функция возвращает указанное имя файла с расширением (включая точку) с изменениями в новом расширении.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Файл, который нужно использовать. |
| `newext` | `String` | Обязательный | Новое расширение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the indicated file name with the extension (including the dot) changed to the new extension.

`fname` — The file to use.

`newext` — The new extension to use.

</details>

[Карточка темы](../Темы/File_Handling.md#p-b3f1a1aed3e5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_change_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_change_ext.htm)

## filename_dir

`filename_dir(fname)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает часть каталога указанного имени файла, которая обычно является той же траекторией, кроме последнего обратного снимка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Файл, который нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the directory part of the indicated file name, which normally is the same as the path except for the final backslash.

`fname` — The file to use.

</details>

[Карточка темы](../Темы/File_Handling.md#p-1e98b6fd39ac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_dir.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_dir.htm)

## filename_drive

`filename_drive(fname)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает информацию о приводе имени файла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Файл, который нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the drive information of the filename.

`fname` — The file to use.

</details>

[Карточка темы](../Темы/File_Handling.md#p-a4db1ab8f773) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_drive.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_drive.htm)

## filename_ext

`filename_ext(fname)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает часть расширения указанного имени файла, включая главную точку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Файл, который нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the extension part of the indicated file name, including the leading dot.

`fname` — The file to use.

</details>

[Карточка темы](../Темы/File_Handling.md#p-4a90315e011e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_ext.htm)

## filename_name

`filename_name(fname)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя части указанного файла, с расширением, но без пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Файл, который нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the name part of the indicated file, with the extension but without the path.

`fname` — The file to use.

</details>

[Карточка темы](../Темы/File_Handling.md#p-d851cffabb7d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_name.htm)

## filename_path

`filename_path(fname)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает часть указанного файла, включая конечный обратный снимок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `Any` | Обязательный | Имя файла и путь использования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the path part of the indicated file path, including the final backslash.

`fname` — The file name and path to use.

</details>

[Карточка темы](../Темы/File_Handling.md#p-2025968e704e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/filename_path.htm)

## get_open_filename

`get_open_filename(filter, fname)` → `String`

**Статус** — Pure=`false`.

Эта функция открывает диалог и просит игрока открыть имя файла с данным фильтром.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter` | `String` | Обязательный | Фильтр типа файла и/или его название. |
| `fname` | `String` | Обязательный | Предлагаемое имя файла. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a dialogue and asks the player for a filename to open with the given filter.

`filter` — The file type filter and/or name.

`fname` — The suggested filename to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция действует только на целях Windows и acOS.
- Важно отметить, что при использовании этой функции она дает определенные разрешения для этого файла на время игры.

[Карточка темы](../Темы/File_Handling.md#p-53c42c29f06d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename.htm)

## get_open_filename_ext

`get_open_filename_ext(filter, fname, directory, caption)` → `String`

**Статус** — Pure=`false`.

Эта функция открывает диалог и просит игрока открыть имя файла с данным фильтром.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter` | `String` | Обязательный | Фильтр типа файла и/или его название. |
| `fname` | `String` | Обязательный | Предлагаемое имя файла. |
| `directory` | `String` | Обязательный | Каталог для начала поиска. |
| `caption` | `String` | Обязательный | Заголовок окна. |

Подсказка имён компилятора — `get_open_filename_ext(filter,fname,dir,title)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a dialogue and asks the player for a filename to open with the given filter.

`filter` — The file type filter and/or name.

`fname` — The suggested filename to use.

`directory` — The directory to start the search from.

`caption` — The caption for the window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция действует только на целях Windows и acOS.
- Важно отметить, что при использовании этой функции она дает определенные разрешения для этого файла на время игры.

[Карточка темы](../Темы/File_Handling.md#p-cfa6feed0f7f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_open_filename_ext.htm)

## get_save_filename

`get_save_filename(filter, fname)` → `String`

**Статус** — Pure=`false`.

Эта функция открывает диалог и просит игрока сохранить имя файла с данным фильтром.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter` | `String` | Обязательный | Фильтр типа файла и/или его название. |
| `fname` | `String` | Обязательный | Предлагаемое имя файла. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a dialogue and asks the player for a filename to save to with the given filter.

`filter` — The file type filter and/or name.

`fname` — The suggested filename to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция действительны только на Windows и мишенях acOS.
- Фильтр имеет форму "имя1 Δmask1 Δname2 Δmask2 &amp;quot; , где маска может содержать различные опции с полуколонной между ними, и вы также можете использовать * для обозначения любой строки.
- Важно отметить, что при использовании этой функции она дает определенные разрешения для этого файла на время игры.

[Карточка темы](../Темы/File_Handling.md#p-87ae11404a3f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename.htm)

## get_save_filename_ext

`get_save_filename_ext(filter, fname, directory, caption)` → `String`

**Статус** — Pure=`false`.

Эта функция открывает диалог и просит игрока сохранить имя файла с данным фильтром.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter` | `String` | Обязательный | Фильтр типа файла и/или его название. |
| `fname` | `String` | Обязательный | Предлагаемое имя файла. |
| `directory` | `String` | Обязательный | Каталог для начала поиска. |
| `caption` | `String` | Обязательный | Заголовок окна. |

Подсказка имён компилятора — `get_save_filename_ext(filter,fname,dir,title)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a dialogue and asks the player for a filename to save to with the given filter.

`filter` — The file type filter and/or name.

`fname` — The suggested filename to use.

`directory` — The directory to start the search from.

`caption` — The caption for the window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция действительны только на Windows и мишенях acOS.
- Фильтр имеет форму "имя1 Δmask1 Δname2 Δmask2 &amp;quot; , где маска может содержать различные опции с полуколонной между ними, и вы также можете использовать * для обозначения любой строки.
- Важно отметить, что при использовании этой функции она дает определенные разрешения для этого файла на время игры.

[Карточка темы](../Темы/File_Handling.md#p-0a047257ce3a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/File_System/get_save_filename_ext.htm)

## ini_close

`ini_close()` → `String`

**Статус** — Pure=`false`.

Эту функцию следует назвать как только вы закончили читать или писать любой открытый файл ini.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function should be called the moment you are finished reading or writing to any open ini file.

</details>

**Особенности применения**

- Если вы не используете функцию после использования любой функции записи INI, то ничего не будет написано на диске, поскольку файлная информация хранится в памяти до тех пор, пока эта функция не будет названа, что заставит писать.
- Функция также возвращает строку с файлом INI, закодированным в ней.
- Это откроет "savedata.ini" и прочитает значение из раздела "Safe1" с ключом "score", а затем закроет файл INI.

[Карточка темы](../Темы/File_Handling.md#p-1c0e773f2d40) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_close.htm)

## ini_key_delete

`ini_key_delete(section, key)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить выбранный ключ (и его соответствующее значение) из файла ini.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел, в котором следует удалить ключ. |
| `key` | `String` | Обязательный | Ключ, который нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove the selected key (and its corresponding value) from an ini file.

`section` — The section to delete a key from.

`key` — The key to delete.

</details>

**Особенности применения**

- Этот пример откроет "savedata.ini" и запишет значение "safe1" &gt; "Score".

[Карточка темы](../Темы/File_Handling.md#p-515e91ac1172) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_delete.htm)

## ini_key_exists

`ini_key_exists(section, key)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, существует ли ключ в ныне открытом инди, и возвращает true, если это так или false иначе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел в открытом файле .ini, чтобы проверить ключ. |
| `key` | `String` | Обязательный | Ключ, который нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks to see if a key exists in the currently open ini and will return true if it does or false otherwise.

`section` — The section in the open .ini file to check a key in.

`key` — The key to check for.

</details>

**Особенности применения**

- Это установит переменную глобальную. Имя "Player1" при отсутствии такого ключа, как "имя".

[Карточка темы](../Темы/File_Handling.md#p-2154fbe15298) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_key_exists.htm)

## ini_open

`ini_open(name)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция открывает новый файл INI для чтения/письма, закрывая открытый файл INI, если таковой имеется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Имя файла .ini. |

Подсказка имён компилятора — `ini_open(fname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a new INI file for reading/writing, closing the currently open INI file if there is any.

`name` — The filename for the .ini file.

</details>

**Особенности применения**

- Это может не сработать, как вы ожидаете, из-за того, что GameMaker был забит песком.
- Если в том месте, которое вы проверяете, не существует файла INI с указанным именем, GameMaker может создать его, но только если вы запишете данные.
- Вы можете открыть только один файл INI в любой момент времени и не забыть использовать ini_close, как только вы закончите читать/записывать файл INI, поскольку информация на самом деле не хранится на диске до тех пор (она также хранится в памяти до тех пор, пока файл не будет закрыт).
- Это откроет "savedata.ini" и прочитает значение оценки в разделе "Safe1" с ключом "score", а затем снова закроет INI.

[Карточка темы](../Темы/File_Handling.md#p-6b77187df55f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open.htm)

## ini_open_from_string

`ini_open_from_string(string)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция создаст файл ini из строки и откроет его для чтения/письма.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, содержащая всю информацию. |

Подсказка имён компилятора — `ini_open_from_string(content)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create an ini file from a string and open it for reading/writing.

`string` — The string containing all the ini information.

</details>

**Особенности применения**

- Обратите внимание, что этот файл INI является временным и будет удален из памяти в момент его закрытия, потеряв любую информацию, которая была в нем хранится, однако функция ini_close возвращает строку полного файла INI, который затем может быть сохранен на сервере или диске.

[Карточка темы](../Темы/File_Handling.md#p-49cc92732588) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open_from_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_open_from_string.htm)

## ini_read_real

`ini_read_real(section, key, default)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для чтения числа из файла данных ini.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел .ini должен быть зачитан. |
| `key` | `String` | Обязательный | Ключ в соответствующем разделе .ini должен быть зачитан из. |
| `default` | `Real` | Обязательный | Значение возврата, если значение не найдено в определенном месте (или файл .ini не существует). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to read a number from an ini data file.

`section` — The section of the .ini to read from.

`key` — The key within the relevant section of the .ini to read from.

`default` — The value to return if a value is not found in the defined place (or the .ini file does not exist). Must be a real number.

</details>

**Особенности применения**

- Это откроет "savedata.ini" и установит счёт в значении "save1" &gt; "score" в нем, а затем снова закроет .ini.

[Карточка темы](../Темы/File_Handling.md#p-b1bbfe79623f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_real.htm)

## ini_read_string

`ini_read_string(section, key, default)` → `String`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для чтения строки (текста) из файла данных ini.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел .ini должен быть зачитан. |
| `key` | `String` | Обязательный | Ключ в соответствующем разделе .ini должен быть зачитан из. |
| `default` | `String` | Обязательный | Строка, которая должна вернуться, если в определенном месте не найдена строка (или файл .ini не существует). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to read a string (text) from an ini data file.

`section` — The section of the .ini to read from.

`key` — The key within the relevant section of the .ini to read from.

`default` — The string to return if a string is not found in the defined place (or the .ini file does not exist). Must be a string.

</details>

**Особенности применения**

- Файлы INI делятся на секции, а затем каждый раздел делится на пары ключевых значений.
- Это откроет "savedata.ini" и установит глобальное имя в строке "save1" &gt; "Name" в ней, а затем снова закроет .ini.

[Карточка темы](../Темы/File_Handling.md#p-72f0943b29ee) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_read_string.htm)

## ini_section_delete

`ini_section_delete(section)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить целый раздел файла ini, который также удалит все пары ключевых значений, которые связаны с ним.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел, подлежащий исключению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete a whole section of an ini file, which will also remove all key-value pairs that are associated with it.

`section` — The section to delete.

</details>

**Особенности применения**

- Этот пример откроет "savedata.ini" и запишет значение "safe1" &gt; "Score".

[Карточка темы](../Темы/File_Handling.md#p-69a410b8912f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_delete.htm)

## ini_section_exists

`ini_section_exists(section)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, существует ли секция в ныне открытой ini, и возвращает true, если это так или false иначе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел в открытом файле .ini, чтобы проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks to see if a section exists in the currently open ini and will return true if it does or false otherwise.

`section` — The section in the open .ini file to check for.

</details>

**Особенности применения**

- Это установит переменную глобальную.

[Карточка темы](../Темы/File_Handling.md#p-ed56133f1fb1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_section_exists.htm)

## ini_write_real

`ini_write_real(section, key, value)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для записи значения (число) в файл данных ini.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел .ini, которому нужно писать. |
| `key` | `String` | Обязательный | Ключ в соответствующем разделе .ini, которому следует писать. |
| `value` | `Real` | Обязательный | Реальная стоимость записи в соответствующее место назначения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to write a value (numeric) to an ini data file.

`section` — The section of the .ini to write to.

`key` — The key within the relevant section of the .ini to write to.

`value` — The real value to write to the relevant destination.

</details>

**Особенности применения**

- Это задаст счёт до 1000, затем откроет "savedata.ini" и запишет это значение для "Save1" &gt; "Score".

[Карточка темы](../Темы/File_Handling.md#p-8752dfd92917) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_real.htm)

## ini_write_string

`ini_write_string(section, key, value)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для записи строки (текста) в файл данных ini.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `String` | Обязательный | Раздел .ini, которому нужно писать. |
| `key` | `String` | Обязательный | Ключ в соответствующем разделе .ini, которому следует писать. |
| `value` | `String` | Обязательный | Строка, чтобы записать в соответствующее место назначения. |

Подсказка имён компилятора — `ini_write_string(section,key,str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to write a string (text) to an ini data file.

`section` — The section of the .ini to write to.

`key` — The key within the relevant section of the .ini to write to.

`value` — The string to write to the relevant destination.

</details>

**Особенности применения**

- Следует отметить, что использование кавычек и выписки при написании строк ini может вызвать проблемы при последующем прочтении данных, поскольку они могут быть преждевременно сокращены.

[Карточка темы](../Темы/File_Handling.md#p-2c3478683594) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Ini_Files/ini_write_string.htm)

## json_decode

`json_decode(string)` → `Any`

**Статус** — Pure=`true`.

Эта функция расшифровывает строки JSON и преобразует её в DS Карту, готовую к использованию в GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка формата JSON, которую вы переходите на функцию для декодирования |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function decodes a JSON string and converts it into a DS Map, ready for use in GameMaker.

`string` — The JSON format string that you are passing to the function for decoding

</details>

**Особенности применения**

- Несмотря на то, что эта функция сохраняет свою актуальность для карт DS, она была заменена функцией json_parse и строк, и мы рекомендуем использовать эту функцию только для поддержки наследия.
- Подробную информацию о том, как работать с СПОН, см. в Руководстве по использованию СПОН в GameMaker году.
- GameMaker создаёт необходимые карты и списки DS из JSON, и для очистки нужно только удалить карту верхнего уровня, а GameMaker автоматически удаляет из памяти все карты и списки внизу.

[Карточка темы](../Темы/File_Handling.md#p-4a9fb256e9ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_decode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_decode.htm)

## json_encode

`json_encode(map, [prettify])` → `String`

**Статус** — Pure=`true`.

Эта функция принимает существующую DS Карту и кодирует ее содержимое как строки JSON.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `map` | `Id.DsMap` | Обязательный | а Карта ДС с информацией для кодирования (или массива) |
| `prettify` | `Bool` | Необязательный | Неважно, следует ли преобразовывать струну JSON. По умолчанию false. |

Подсказка имён компилятора — `json_encode(ds_map, [prettify])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes an existing DS Map and encodes its contents as a JSON string.

`map` — a DS map with the information to encode (or an array)

`prettify` — Whether of not the result JSON string should be prettified. Defaults to false.

</details>

**Особенности применения**

- Несмотря на то, что эта функция сохраняет свою актуальность для карт DS, она была заменена функцией json_stringify и строк, и мы рекомендуем использовать эту функцию только для поддержки наследия.
- Подробную информацию о том, как работать с СПОН, см. в Руководстве по использованию СПОН в GameMaker году.
- Строка JSON может использоваться, например, как часть вызова http_post_string или быть записана в файл, так что данные могут храниться снаружи.

[Карточка темы](../Темы/File_Handling.md#p-0e4616633fa1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_encode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_encode.htm)

## json_parse

`json_parse(json, [filter], [inhibit_string_convert])` → `Any`

**Статус** — Pure=`true`.

Эта функция может использоваться для обработки строк JSON (либо ранее созданных с использованием json_stringify(), либо из любого другого действительного источника) и преобразования их в набор массивов или структов, где массив равен массиву JSON и struct эквиваленту объекта JSON.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `json` | `String` | Обязательный | ИСПОН должен обработать |
| `filter` | `Function` | Необязательный | Функция фильтра, зазванная для каждого элемента значения, описанного в данных - функция берет 2 аргумента (ключ и значение) и возвращает значение (это значение, которое затем помещается в конечный выход). |
| `inhibit_string_convert` | `Bool` | Необязательный | Включить или отключить автоматическое преобразование струн в идентификаторы / in64 / nans и бесконечности. (по умолчанию false) |

Подсказка имён компилятора — `json_parse(json, [filter_func], [inhibit_string_convert])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to parse a JSON string (either previously created using json_stringify() or from any other valid source), and convert it into a collection of arrays or structs, where an array is the equivalent of a JSON array and a struct is the equivalent of a JSON object.

`json` — The JSON to parse

`filter` — filter function called for each value element parsed in the data - function takes 2 arguments (key and value) and returns a value (this is the value that is then placed in the final output)

`inhibit_string_convert` — Enable or disable the automatic conversion of strings into handles / int64 / nans and infinities. (default is false)

</details>

**Особенности применения**

- Подробную информацию о том, как работать с СПОН, см. в Руководстве по использованию СПОН в GameMaker году.
- ПРИМЕЧАНИЕ Вы заметите, что в строке JSON содержится обратный (\) перед каждой двойной цитатой () внутри: json = " { \" myObj Это для обеспечения того, чтобы двойная цитата была истолкована как реальный символ в строке, вместо того, чтобы быть прочитанной как часть кода и преждевременно закрыть строки. Таким образом мы используем обратный удар для "изобретения" двойной цитаты.
- СПОН следует либо создать ранее с использованием json_stringify, либо получить из любого другого действительного источника.
- Вы поставляете строку в parse, и функция возвращает массив верхнего уровня или struct, который затем может быть использован в вашем коде.

[Карточка темы](../Темы/File_Handling.md#p-b85a8d5f2b1c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_parse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_parse.htm)

## json_stringify

`json_stringify(val, [prettify], [filter])` → `String`

**Статус** — Pure=`true`.

С помощью функции можно преобразовать одиночные или венчаемые строки и массивы в действительные строки JSON.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Any` | Обязательный | Исходное значение для struct или массива для преобразования в строки JSON |
| `prettify` | `Bool` | Необязательный | Неважно, следует ли преобразовывать струну JSON. По умолчанию false. |
| `filter` | `Function` | Необязательный | Функция фильтра, заданная для каждого элемента значения, кодированного в выводе - функция принимает 2 аргумента (ключ и значение) и возвращает значение (это значение, которое затем устанавливается в конечный выход). |

Подсказка имён компилятора — `json_stringify(val, [prettify], [filter_func])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can convert single or nested structs and arrays into a valid JSON string.

`val` — The reference value for a struct or array to convert into a JSON string

`prettify` — Whether of not the result JSON string should be prettified. Defaults to false.

`filter` — filter function called for each value element encoded in the output - function takes 2 arguments (key and value) and returns a value (this is the value that is then placed in the final output)

</details>

**Особенности применения**

- Подробную информацию о том, как работать с СПОН, см. в Руководстве по использованию СПОН в GameMaker году.
- Вы поставляете первоначальное значение для использования (строка или стрелка), и затем функция будет "укреплять" его, т.е. преобразовывать его в струну JSON (преобразование GameMaker массива в массивы JSON, и GameMaker структа в объекты JSON).

[Карточка темы](../Темы/File_Handling.md#p-145960dd2994) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_stringify.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/json_stringify.htm)

## load_csv

`load_csv(filename)` → `Id.DsGrid`

**Статус** — Pure=`true`.

Эта функция загрузит файл формата CSV и преобразует его в сетку DS, возвращая уникальное идентификационное значение для созданной сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Название файла, который должен открыться (как строки) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will load a CSV format file and convert it into a DS grid, returning the unique ID value for the grid created.

`filename` — The name of the file to open (as a string)

</details>

**Особенности применения**

- Файл CSV должен соответствовать спецификации CSV.
- Это загрузит каждую клетку как нитку, даже если она содержит только числа.

[Карточка темы](../Темы/File_Handling.md#p-fae0b69dc80c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/load_csv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/load_csv.htm)

## md5_file

`md5_file(filename)` → `String`

**Статус** — Pure=`true`.

Эта функция генерирует уникальный хэш MD5 для данного файла, который может храниться для последующего использования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Файл для создания хэша MD5. |

Подсказка имён компилятора — `md5_file(fname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function generates a unique MD5 hash for the given file which can be stored for later use.

`filename` — The file to generate the MD5 hash for.

</details>

[Карточка темы](../Темы/File_Handling.md#p-83f28c39deba) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_file.htm)

## md5_string_unicode

`md5_string_unicode(string)` → `String`

**Статус** — Pure=`true`.

Эта функция будет использовать входные строки Unicode (что составляет 16 бит для каждого символа) и возвращать 32-образную гексадековую хэшу MD5, которая является уникальной для этой строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Путь к хеше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take an input Unicode string (which is 16bits for each character) and return the 32-character hexadecimal MD5 hash that is unique to that string.

`string` — The string to hash.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Существует два формата для кодировки MD5, UTF-8 и Unicode. Оба формата предназначены для облегчения связи с различными настройками серверов, но наиболее часто используется Unicode.

[Карточка темы](../Темы/File_Handling.md#p-4b42d283a95f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_unicode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_unicode.htm)

## md5_string_utf8

`md5_string_utf8(string)` → `String`

**Статус** — Pure=`true`.

Эта функция будет использовать входные строки UTF-8 (которые имеют переменное число байтов на символ) и возвращать 32-образный гексадековый хэш MD5, который является уникальным для этой строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Путь к хеше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take an input UTF-8 string (which has a variable number of bytes per character) and return the 32-character hexadecimal MD5 hash that is unique to that string.

`string` — The string to hash.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Существует два формата для кодировки MD5, UTF-8 и Unicode. Оба формата предназначены для облегчения связи с различными настройками серверов, но наиболее часто используется Unicode.

[Карточка темы](../Темы/File_Handling.md#p-d1c7e7774abd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_utf8.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/md5_string_utf8.htm)

## sha1_file

`sha1_file(filename)` → `String`

**Статус** — Pure=`true`.

Эта функция будет использовать файл ввода и возвращать значение хеширования в размере 160 бит в формате ASCII, уникальном для этого файла, которое будет использоваться для проверки целостности на любой более поздний срок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Файл для создания хэша. |

Подсказка имён компилятора — `sha1_file(fname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take an input file and return a 160 bit hash value in ASCII format unique to that file to be used for integrity verification at any later date.

`filename` — The file to generate the sha1 hash for.

</details>

[Карточка темы](../Темы/File_Handling.md#p-a6708466c620) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_file.htm)

## sha1_string_unicode

`sha1_string_unicode(string)` → `String`

**Статус** — Pure=`true`.

Эта функция будет использовать входные строки Unicode и возвращать 160 битное значение хеширования в формате ASCII.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Путь к хеше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take an input Unicode string and returns a 160 bit hash value in ASCII format.

`string` — The string to hash.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Существует два формата кодировки SHA-1: UTF-8 и Unicode. Оба формата предназначены для облегчения связи с различными настройками серверов, но наиболее часто используется Unicode.

[Карточка темы](../Темы/File_Handling.md#p-9e406498b4c0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_unicode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_unicode.htm)

## sha1_string_utf8

`sha1_string_utf8(string)` → `String`

**Статус** — Pure=`true`.

Эта функция будет использовать входные строки UTF-8 (которые имеют переменное число байтов на персонаж) и возвращать значение хеширования 160 бит в формате ASCII.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Путь к хеше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take an input UTF-8 string (which has a variable number of bytes per character) and returns a 160 bit hash value in ASCII format.

`string` — The string to hash.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Существует два формата кодировки SHA-1: UTF-8 и Unicode. Оба формата предназначены для облегчения связи с различными настройками серверов, но наиболее часто используется Unicode.

[Карточка темы](../Темы/File_Handling.md#p-48dd7dac4e2c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_utf8.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/sha1_string_utf8.htm)

## zip_add_file

`zip_add_file(zip_object, dest, src)` → `Real`

**Статус** — Pure=`false`.

Эта функция будет добавлять ссылку на указанный исходный файл с заданной линией назначения в указанном файле Zip.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `zip_object` | `Struct.Zip` | Обязательный | Объект, к которому следует добавить файл. |
| `dest` | `String` | Обязательный | Путь назначения в файле "Зип". |
| `src` | `String` | Обязательный | Путь к исходному файлу будет добавлен. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add a reference to the specified source file with the desired destination path in the specified zip file.

`zip_object` — The zip object which the file should be added to.

`dest` — The destination path within the zip file.

`src` — The path to the source file to be added.

</details>

**Особенности применения**

- Если вызов будет успешным, функция возвратит 0, иначе она повернет в смертельную ошибку.
- Файл src загружается только после вызова zip_save позже, так что неверный файл не отбрасывает ошибку во время этого звонка.
- Это создает новый файл ZIP, добавляет два файла к нему (с вторым файлом в субдиректорах под названием звуки/) и затем сохраняет ZIP на диске как загрузку.zip.

[Карточка темы](../Темы/File_Handling.md#p-64a61466bc1d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_add_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_add_file.htm)

## zip_create

`zip_create()` → `Struct.Zip`

**Статус** — Pure=`false`.

Эта функция создаст новый объект, к которому можно добавить файлы.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a new zip object which files can be added to.

</details>

**Особенности применения**

- Файлы, добавленные в файл ZIP, всегда сжимаются при максимальном уровне сжатия.
- Файл ZIP автоматически собирают мусор, когда он больше не упоминается.
- Это создает новый файл ZIP, добавляет два файла к нему (с вторым файлом в субдиректорах под названием звуки/) и затем сохраняет ZIP на диске как загрузку.zip.

[Карточка темы](../Темы/File_Handling.md#p-9ba753305777) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_create.htm)

## zip_save

`zip_save([zip_object], [path])` → `Real`

**Статус** — Pure=`false`.

Эта функция сохранит объект в виде зип-потока на заданном пути.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `zip_object` | `Struct.Zip` | Необязательный | Щип-объект, который нужно сохранить. |
| `path` | `String` | Необязательный | Дорогу, куда нужно сохранить молнию. |

Подсказка имён компилятора — `zip_save(zip_object, path)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will save a zip object to the specified path.

`zip_object` — The zip object to be saved.

`path` — The path the zip should be saved to.

</details>

**Особенности применения**

- Если вызов удался, ID запроса возвращается, и позднее при помощи этого идентификатора запускается Async Sохранение/загрузка.
- Карта async_load в событии Сохранить/Загрузить будет содержать следующие ключи:
- Это создает новый файл ZIP, добавляет два файла к нему (с вторым файлом в субдиректорах под названием звуки/) и затем сохраняет ZIP на диске как загрузку.zip.

[Карточка темы](../Темы/File_Handling.md#p-f3de30adb7f7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_save.htm)

## zip_unzip

`zip_unzip(zip_file, target_directory)` → `Real`

**Статус** — Pure=`true`.

Эта функция откроет хранящийся файл с помощью zip и выведет его содержание из данного каталога.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `zip_file` | `String` | Обязательный | Откройте файл Zip |
| `target_directory` | `String` | Обязательный | Адресный каталог для извлечения файлов |

Подсказка имён компилятора — `zip_unzip(file, destPath)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will open a stored zip file and extract its contents to the given directory.

`zip_file` — The zip file to open

`target_directory` — The target directory to extract the files to

</details>

**Особенности применения**

- Если вы не предлагаете полный путь к каталогу ZIP, то будет использован текущий корень диска, и если вы хотите поместить его на относительной траектории рабочего каталога игровой связки, тогда вам следует использовать working_directory переменную как часть пути (относительные пути с использованием "". или ".." не будут работать).
- Функция возвращает значение, указывающее количество собранных файлов, или возвращает 0 или менее, если извлечение не сработало.
- Эта функция синхронизирована и может вызвать замерзание игры, пока она вычитает ZIP.

[Карточка темы](../Темы/File_Handling.md#p-9d509a54028a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip.htm)

## zip_unzip_async

`zip_unzip_async(zip_file, target_directory)` → `Real`

**Статус** — Pure=`true`.

Эта функция будет открывать хранящийся файл с помощью zip и асинхронно извлекать его содержание из данного каталога.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `zip_file` | `String` | Обязательный | Откройте файл Zip |
| `target_directory` | `String` | Обязательный | Адресный каталог для извлечения файлов |

Подсказка имён компилятора — `zip_unzip_async(file, destPath)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will open a stored zip file and extract its contents to the given directory asynchronously.

`zip_file` — The zip file to open

`target_directory` — The target directory to extract the files to

</details>

**Особенности применения**

- Если вызов удался, ID запроса возвращается, и позднее при помощи этого идентификатора запускается Async Sохранение/загрузка.
- Эта функция вызовет фатальную ошибку, если она будет названа между buffer_async_group_begin и buffer_async_group_end звонками.
- Прочитайте страницу zip_unzip для ограничений файловой системы.

[Карточка темы](../Темы/File_Handling.md#p-9ff7d71d230f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/File_Handling/Encoding_And_Hashing/zip_unzip_async.htm)
