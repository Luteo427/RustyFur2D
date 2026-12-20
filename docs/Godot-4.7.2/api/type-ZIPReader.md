# ZIPReader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/zip/doc_classes/ZIPReader.xml)

Позволяет читать содержимое ZIP-файла.

Этот класс реализует считываниеь, с помощью которого можно извлекать содержимое отдельных файлов внутри архива ZIP. См. также [ZIPPacker](type-ZIPPacker.md).


```
# Прочитать один файл из ZIP-архива.
func read_zip_file():
	var reader = ZIPReader.new()
	var err = reader.open("user://archive.zip")
	if err != OK:
		return PackedByteArray()
	var res = reader.read_file("hello.txt")
	reader.close()
	return res

# Извлеките все файлы из ZIP-архива, сохранив каталоги внутри.
# Это похоже на функцию «Извлечь все» в большинстве менеджеров архивов.
func extract_all_from_zip():
	var reader = ZIPReader.new()
	reader.open("res://archive.zip")

	# Каталог назначения для извлеченных файлов (эта папка должна существовать до извлечения).
	# Не все ZIP-архивы помещают все в одну корневую папку,
	# это означает, что после извлечения в `root_dir` может быть создано несколько файлов/папок.
	var root_dir = DirAccess.open("user://")

	var files = reader.get_files()
	for file_path in files:
		# If the current entry is a directory.
		if file_path.ends_with("/"):
			root_dir.make_dir_recursive(file_path)
			continue

		# Записывайте содержимое файлов, автоматически создавая папки при необходимости.
		# Не все ZIP-архивы строго упорядочены, поэтому нам нужно сделать это на всякий случай.
		# запись файла предшествует записи папки.
		root_dir.make_dir_recursive(root_dir.get_current_dir().path_join(file_path).get_base_dir())
		var file = FileAccess.open(root_dir.get_current_dir().path_join(file_path), FileAccess.WRITE)
		var buffer = reader.read_file(file_path)
		file.store_buffer(buffer)
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-83f2e804f99b54"></a>

### `close() → int`

[zip_reader.cpp, строка 47](../source/modules/e4fa4500c3ca3c.html#f1)

Перечисление результата `Error`

Закрывает основные ресурсы, используемые этим экземпляром.

<a id="entry-8c290141f56cb2"></a>

### `file_exists(path: String, case_sensitive: bool = true) → bool`

[zip_reader.cpp, строка 129](../source/modules/e4fa4500c3ca3c.html#f4)

Возвращает `true`, если файл содержится в загруженном zip архиве.
Должен быть вызван после `open`.

<a id="entry-a7ede06bc2aadf"></a>

### `get_compression_level(path: String, case_sensitive: bool = true) → int`

[zip_reader.cpp, строка 144](../source/modules/e4fa4500c3ca3c.html#f5)

Возвращает уровень сжатия файла в загруженном zip-архиве. Возвращает `-1`, если файл не существует или произошла какая-либо другая ошибка. Необходимо вызывать после `open`.

<a id="entry-cfa80eeb980620"></a>

### `get_files() → PackedStringArray`

[zip_reader.cpp, строка 59](../source/modules/e4fa4500c3ca3c.html#f2)

Возвращает список всех имён файлов в загруженном архиве.
Должен быть вызван после `open`.

<a id="entry-cb217bc4151b91"></a>

### `open(path: String) → int`

[zip_reader.cpp, строка 37](../source/modules/e4fa4500c3ca3c.html#f0)

Перечисление результата `Error`

Открывает zip-архив по переданному `path` и читает его индекс файла.

<a id="entry-9dd46716606493"></a>

### `read_file(path: String, case_sensitive: bool = true) → PackedByteArray`

[zip_reader.cpp, строка 92](../source/modules/e4fa4500c3ca3c.html#f3)

Загружает все содержимое файла из загруженного zip-архива в память и возвращает его.
Должен вызываться после `open`.

## Реализация в исходниках

- [modules/zip/zip_reader.cpp](../source/modules/e4fa4500c3ca3c.html)
