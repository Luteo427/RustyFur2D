# PCKPacker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PCKPacker.xml)

Создает пакеты, которые можно загрузить в работающий проект.

[PCKPacker](type-PCKPacker.md) используется для создания пакетов, которые можно загрузить в работающий проект с помощью `ProjectSettings.load_resource_pack`.



```gdscript
var packer = PCKPacker.new()
packer.pck_start("test.pck")
packer.add_file("res://text.txt", "text.txt")
packer.flush()
```




```csharp
var packer = new PckPacker();
packer.PckStart("test.pck");
packer.AddFile("res://text.txt", "text.txt");
packer.Flush();
```



Вышеуказанный [PCKPacker](type-PCKPacker.md) создает пакет `test.pck`, затем добавляет файл с именем `text.txt` в корень пакета.
**Примечание:** PCK — это собственный формат файла пакета Godot. Чтобы создать архивы ZIP, которые может прочитать любая программа, используйте вместо этого [ZIPPacker](type-ZIPPacker.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4d0373736aa314"></a>

### `add_file(target_path: String, source_path: String, encrypt: bool = false) → int`

[pck_packer.cpp, строка 150](../source/core/3c36131bd131c8.html#f4)

Перечисление результата `Error`

Добавляет файл `source_path` в текущий пакет PCK по внутреннему пути `target_path`. Префикс `res://` для `target_path` является необязательным и удаляется внутренне. Содержимое файла немедленно записывается в PCK.

<a id="entry-ed002fb0bcb980"></a>

### `add_file_from_buffer(target_path: String, data: PackedByteArray, encrypt: bool = false) → int`

[pck_packer.cpp, строка 162](../source/core/3c36131bd131c8.html#f5)

Перечисление результата `Error`

Добавляет `data` в текущий пакет PCK по внутреннему пути `target_path`. Префикс `res://` для `target_path` является необязательным и удаляется внутри программы. Содержимое файла немедленно записывается в PCK.

<a id="entry-12a31a82394152"></a>

### `add_file_removal(target_path: String) → int`

[pck_packer.cpp, строка 132](../source/core/3c36131bd131c8.html#f3)

Перечисление результата `Error`

Регистрирует удаление файла внутреннего пути `target_path` в PCK. Это в основном используется для исправлений. Если файл по этому пути был загружен из предыдущего PCK, он будет удален. Префикс `res://` для `target_path` является необязательным и удаляется внутренне.

<a id="entry-c243532d6447d2"></a>

### `flush(verbose: bool = false) → int`

[pck_packer.cpp, строка 216](../source/core/3c36131bd131c8.html#f7)

Перечисление результата `Error`

Записывает каталог файлов и закрывает PCK. Если `verbose` равен `true`, список добавленных файлов будет выведен на консоль для упрощения отладки.
**Примечание:** [PCKPacker](type-PCKPacker.md) автоматически сбрасывается при освобождении, что происходит, когда он выходит из области действия или когда ему присваивается `null`. В C# ссылка должна быть удалена после использования либо с помощью оператора `using`, либо путем прямого вызова метода `Dispose`.

<a id="entry-3422d08975c9e7"></a>

### `pck_start(pck_path: String, alignment: int = 32, key: String = "0000000000000000000000000000000000000000000000000000000000000000", encrypt_directory: bool = false) → int`

[pck_packer.cpp, строка 58](../source/core/3c36131bd131c8.html#f2)

Перечисление результата `Error`

Создает новый файл PCK по пути к файлу `pck_path`. Расширение файла `.pck` не добавляется автоматически, поэтому оно должно быть частью `pck_path` (хотя это не обязательно).

## Реализация в исходниках

- [core/io/pck_packer.cpp](../source/core/3c36131bd131c8.html)
