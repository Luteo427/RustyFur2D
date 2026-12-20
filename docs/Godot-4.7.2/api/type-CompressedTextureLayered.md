# CompressedTextureLayered

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CompressedTextureLayered.xml)

Базовый класс для массивов текстур, которые при необходимости можно сжать.

Базовый класс для [CompressedTexture2DArray](type-CompressedTexture2DArray.md) и [CompressedTexture3D](type-CompressedTexture3D.md). Не может использоваться напрямую, но содержит все функции, необходимые для доступа к производным типам ресурсов. См. также [TextureLayered](type-TextureLayered.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-66c9e7d70dcb2c"></a>

### `load(path: String) → int`

[compressed_texture.cpp, строка 680](../source/scene/7be2bfe6e3f5b0.html#f38)

Перечисление результата `Error`

Загружает текстуру по адресу `path`.

## Свойства

<a id="entry-7bcbe746398228"></a>

### `load_path`

Тип `String` · Запись `load` · Чтение `get_load_path` · По умолчанию `""`

Путь, по которому должна быть загружена текстура.

## Дополнительные методы в дампе Windows

<a id="entry-7c3cef8a8f44aa"></a>

### `get_load_path() → String`

[compressed_texture.cpp, строка 715](../source/scene/7be2bfe6e3f5b0.html#f39)

Возвращает значение свойства `load_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/compressed_texture.cpp](../source/scene/7be2bfe6e3f5b0.html)
