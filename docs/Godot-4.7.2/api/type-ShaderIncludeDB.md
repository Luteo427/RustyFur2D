# ShaderIncludeDB

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ShaderIncludeDB.xml)

Внутренняя база данных встроенных файлов шейдеров.

Этот объект содержит фрагменты шейдеров из внутренних шейдеров Godot. Их можно использовать, когда требуется доступ к внутренним униформным буферам и/или внутренним функциям, например, при составлении эффектов композитора или вычислительных шейдеров. Загружаются только фрагменты для текущего устройства рендеринга.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-85626e3af3767f"></a>

### `get_built_in_include_file(filename: String) → String`

[shader_include_db.cpp, строка 61](../source/servers/f155f63aa36ac2.html#f4)

Модификаторы `static`

Возвращает код для встроенного фрагмента шейдера. Вы также можете получить к нему доступ в коде шейдера через `#include "filename"`.

<a id="entry-62f81523766aaf"></a>

### `has_built_in_include_file(filename: String) → bool`

[shader_include_db.cpp, строка 57](../source/servers/f155f63aa36ac2.html#f3)

Модификаторы `static`

Возвращает `true`, если включаемый файл с таким именем существует.

<a id="entry-549b1b3668ab0b"></a>

### `list_built_in_include_files() → PackedStringArray`

[shader_include_db.cpp, строка 47](../source/servers/f155f63aa36ac2.html#f2)

Модификаторы `static`

Возвращает список встроенных включаемых файлов, которые в данный момент зарегистрированы.

## Реализация в исходниках

- [servers/rendering/shader_include_db.cpp](../source/servers/f155f63aa36ac2.html)
