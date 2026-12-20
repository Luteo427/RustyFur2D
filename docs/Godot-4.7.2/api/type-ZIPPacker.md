# ZIPPacker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/zip/doc_classes/ZIPPacker.xml)

Позволяет создавать ZIP-файлы.

Этот класс реализует модуль записи, который позволяет хранить несколько больших двоичных объектов в ZIP-архиве. Смотрите также [ZIPReader](type-ZIPReader.md) и [PCKPacker](type-PCKPacker.md).


```
# Создайте ZIP-архив с одним файлом в корне.
func write_zip_file():
	var writer = ZIPPacker.new()
	var err = writer.open("user://archive.zip")
	if err != OK:
		return err
	writer.start_file("hello.txt")
	writer.write_file("Hello World".to_utf8_buffer())
	writer.close_file()

	writer.close()
	return OK
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-f410cb49019200"></a>

### `add_directory(path: String, permissions: int = 493, modified_time: int = 0) → int`

[zip_packer.cpp, строка 138](../source/modules/097c4d4a1b84c5.html#f7)

Перечисление результата `Error`

Аргумент `permissions` · Перечисление `FileAccess.UnixPermissionFlags` · Битовая маска `true`

Добавляет каталог в архив. Если `modified_time` установлен в `0`, используется текущее системное время.
**Примечание:** Каталоги автоматически создаются при вызове `start_file`. Используйте эту функцию перед добавлением файлов, чтобы создать каталоги с пользовательскими правами доступа и временем модификации.

<a id="entry-83f2e804f99b54"></a>

### `close() → int`

[zip_packer.cpp, строка 48](../source/modules/097c4d4a1b84c5.html#f1)

Перечисление результата `Error`

Закрывает основные ресурсы, используемые этим экземпляром.

<a id="entry-683692bfe3298b"></a>

### `close_file() → int`

[zip_packer.cpp, строка 132](../source/modules/097c4d4a1b84c5.html#f6)

Перечисление результата `Error`

Прекращает запись в файл внутри архива.
Это приведет к сбою, если нет открытого файла.

<a id="entry-adf42306ffe44a"></a>

### `open(path: String, append: int = 0) → int`

[zip_packer.cpp, строка 38](../source/modules/097c4d4a1b84c5.html#f0)

Перечисление результата `Error`

Аргумент `append` · Перечисление `ZIPPacker.ZipAppend`

Открывает zip-файл для записи по указанному пути, используя указанный режим записи.
Должен вызываться прежде всего остального.

<a id="entry-fcee865010e8b4"></a>

### `start_file(path: String, permissions: int = 420, modified_time: int = 0) → int`

[zip_packer.cpp, строка 70](../source/modules/097c4d4a1b84c5.html#f4)

Перечисление результата `Error`

Аргумент `permissions` · Перечисление `FileAccess.UnixPermissionFlags` · Битовая маска `true`

Начинает запись в файл внутри архива. Одновременно может быть записан только один файл. Если `modified_time` установлен в `0`, используется текущее системное время.
Должен вызываться после `open`.

<a id="entry-63e5cbd459eef8"></a>

### `write_file(data: PackedByteArray) → int`

[zip_packer.cpp, строка 126](../source/modules/097c4d4a1b84c5.html#f5)

Перечисление результата `Error`

Записать полученный `data` в файл.
Должен вызываться после `start_file`.

## Свойства

<a id="entry-8356c7335a378d"></a>

### `compression_level`

Тип `int` · Запись `set_compression_level` · Чтение `get_compression_level` · По умолчанию `-1`

Уровень сжатия, используемый при вызове `start_file`. Используйте `ZIPPacker.CompressionLevel` в качестве значений.

## Константы и перечисления

<a id="entry-2ec4782a5f1eb3"></a>

### `APPEND_CREATE`

Значение `0` · Перечисление `ZipAppend`

Создать новый zip-архив по указанному пути.

<a id="entry-cbee974daf4178"></a>

### `APPEND_CREATEAFTER`

Значение `1` · Перечисление `ZipAppend`

Добавить новый zip-архив в конец существующего файла по указанному пути.

<a id="entry-a0bd5081019d49"></a>

### `APPEND_ADDINZIP`

Значение `2` · Перечисление `ZipAppend`

Добавить новые файлы в существующий zip-архив по указанному пути.

<a id="entry-7bf763328f52ee"></a>

### `COMPRESSION_DEFAULT`

Значение `-1` · Перечисление `CompressionLevel`

Запустите файл с уровнем сжатия Deflate по умолчанию (`6`). Это хороший компромисс между скоростью и размером файла.

<a id="entry-5591453a752842"></a>

### `COMPRESSION_NONE`

Значение `0` · Перечисление `CompressionLevel`

Запустите файл без сжатия. Это также известно как режим сжатия "Store" и является самым быстрым методом упаковки файлов в архив ZIP. Рассмотрите возможность использования этого режима для уже сжатых файлов (например, файлов JPEG, PNG, MP3 или Ogg Vorbis).

<a id="entry-36597c864a506d"></a>

### `COMPRESSION_FAST`

Значение `1` · Перечисление `CompressionLevel`

Запустите файл с самым быстрым уровнем сжатия Deflate (`1`). Это обеспечивает быстрое сжатие, но приводит к увеличению размера файла по сравнению с `COMPRESSION_DEFAULT`. Скорость распаковки обычно не зависит от выбранного уровня сжатия.

<a id="entry-67866945c13162"></a>

### `COMPRESSION_BEST`

Значение `9` · Перечисление `CompressionLevel`

Создайте файл с оптимальным уровнем сжатия Deflate (`9`). Этот вариант сжатия медленнее, но размер файла меньше, чем у `COMPRESSION_DEFAULT`. Скорость распаковки, как правило, не зависит от выбранного уровня сжатия.

## Дополнительные методы в дампе Windows

<a id="entry-9b48afede77699"></a>

### `set_compression_level(compression_level: int) → void`

[zip_packer.cpp, строка 61](../source/modules/097c4d4a1b84c5.html#f2)

Записывает значение свойства `compression_level`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6d9c5554de331c"></a>

### `get_compression_level() → int`

[zip_packer.cpp, строка 66](../source/modules/097c4d4a1b84c5.html#f3)

Возвращает значение свойства `compression_level`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/zip/zip_packer.compat.inc](../source/modules/6baf4f383a5a6d.html)
- [modules/zip/zip_packer.cpp](../source/modules/097c4d4a1b84c5.html)
