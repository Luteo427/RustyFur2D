# Texture3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Texture3D.xml)

Базовый класс для трехмерных текстур.

Базовый класс для [ImageTexture3D](type-ImageTexture3D.md) и [CompressedTexture3D](type-CompressedTexture3D.md). Не может использоваться напрямую, но содержит все функции, необходимые для доступа к производным типам ресурсов. [Texture3D](type-Texture3D.md) — базовый класс для всех типов 3-мерных текстур. См. также [TextureLayered](type-TextureLayered.md).
Все изображения должны иметь одинаковую ширину, высоту и количество уровней mipmap.
Чтобы создать такой файл текстуры самостоятельно, повторно импортируйте файлы изображений с помощью предустановок импорта редактора Godot.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-6c726fcc4f2735"></a>

### `_get_data() → Image[]`

Модификаторы `virtual required const`

Вызывается при запросе данных [Texture3D](type-Texture3D.md).

<a id="entry-e84c617f06efbc"></a>

### `_get_depth() → int`

Модификаторы `virtual required const`

Вызывается при запросе глубины [Texture3D](type-Texture3D.md).

<a id="entry-f0340179214d78"></a>

### `_get_format() → int`

Модификаторы `virtual required const`

Перечисление результата `Image.Format`

Вызывается при запросе формата [Texture3D](type-Texture3D.md).

<a id="entry-b40c9f9c54f199"></a>

### `_get_height() → int`

Модификаторы `virtual required const`

Вызывается при запросе высоты [Texture3D](type-Texture3D.md).

<a id="entry-2d2c834c3161d7"></a>

### `_get_width() → int`

Модификаторы `virtual required const`

Вызывается при запросе ширины [Texture3D](type-Texture3D.md).

<a id="entry-9f76a6f290d84f"></a>

### `_has_mipmaps() → bool`

Модификаторы `virtual required const`

Вызывается при запросе наличия MIP-карт в [Texture3D](type-Texture3D.md).

<a id="entry-a79ce462386256"></a>

### `create_placeholder() → Resource`

[texture.cpp, строка 225](../source/scene/7c01a5400c2180.html#f24)

Модификаторы `const`

Создает версию-заполнитель этого ресурса ([PlaceholderTexture3D](type-PlaceholderTexture3D.md)).

<a id="entry-a7a99b667445f4"></a>

### `get_data() → Image[]`

[texture.cpp, строка 197](../source/scene/7c01a5400c2180.html#f22)

Модификаторы `const`

Возвращает данные [Texture3D](type-Texture3D.md) в виде массива [Image](type-Image.md). Каждое [Image](type-Image.md) представляет *срез* [Texture3D](type-Texture3D.md), при этом различные срезы отображаются на разных уровнях глубины (ось Z).

<a id="entry-30a4bd5856048f"></a>

### `get_depth() → int`

[texture.cpp, строка 185](../source/scene/7c01a5400c2180.html#f20)

Модификаторы `const`

Возвращает глубину [Texture3D](type-Texture3D.md) в пикселях. Глубина обычно представлена осью Z (измерение, отсутствующее в [Texture2D](type-Texture2D.md)).

<a id="entry-3701044955c5db"></a>

### `get_format() → int`

[texture.cpp, строка 167](../source/scene/7c01a5400c2180.html#f17)

Модификаторы `const`

Перечисление результата `Image.Format`

Возвращает текущий формат, используемый этой текстурой.

<a id="entry-10d4e9f1e9d273"></a>

### `get_height() → int`

[texture.cpp, строка 179](../source/scene/7c01a5400c2180.html#f19)

Модификаторы `const`

Возвращает высоту [Texture3D](type-Texture3D.md) в пикселях. Ширина обычно представлена осью Y.

<a id="entry-6672526777e3a5"></a>

### `get_width() → int`

[texture.cpp, строка 173](../source/scene/7c01a5400c2180.html#f18)

Модификаторы `const`

Возвращает ширину [Texture3D](type-Texture3D.md) в пикселях. Ширина обычно представлена осью X.

<a id="entry-184fbb7ef107d8"></a>

### `has_mipmaps() → bool`

[texture.cpp, строка 191](../source/scene/7c01a5400c2180.html#f21)

Модификаторы `const`

Возвращает `true`, если [Texture3D](type-Texture3D.md) сгенерировал MIP-карты.

## Реализация в исходниках

- [scene/resources/texture.cpp](../source/scene/7c01a5400c2180.html)
