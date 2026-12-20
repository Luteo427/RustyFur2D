# TextureLayered

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextureLayered.xml)

Базовый класс для типов текстур, которые содержат данные нескольких [Image](type-Image.md). Каждое изображение имеет одинаковый размер и формат.

Базовый класс для [ImageTextureLayered](type-ImageTextureLayered.md) и [CompressedTextureLayered](type-CompressedTextureLayered.md). Не может использоваться напрямую, но содержит все функции, необходимые для доступа к производным типам ресурсов. См. также [Texture3D](type-Texture3D.md).
Данные задаются на основе каждого слоя. Для [Texture2DArray](type-Texture2DArray.md) слой определяет слой массива.
Все изображения должны иметь одинаковую ширину, высоту и количество уровней mipmap.
[TextureLayered](type-TextureLayered.md) можно загрузить с помощью `ResourceLoader.load`.
Внутренне Godot сопоставляет эти файлы с их соответствующими аналогами в целевом драйвере рендеринга (Vulkan, OpenGL3).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-f0340179214d78"></a>

### `_get_format() → int`

Модификаторы `virtual required const`

Перечисление результата `Image.Format`

Вызывается при запросе формата [TextureLayered](type-TextureLayered.md).

<a id="entry-b40c9f9c54f199"></a>

### `_get_height() → int`

Модификаторы `virtual required const`

Вызывается при запросе высоты [TextureLayered](type-TextureLayered.md).

<a id="entry-aa2abc3082fbb0"></a>

### `_get_layer_data(layer_index: int) → Image`

Модификаторы `virtual required const`

Вызывается при запросе данных для слоя в [TextureLayered](type-TextureLayered.md).

<a id="entry-a019697026c4f3"></a>

### `_get_layered_type() → int`

Модификаторы `virtual required const`

Вызывается при запросе типа слоев в [TextureLayered](type-TextureLayered.md).

<a id="entry-0018caa970c090"></a>

### `_get_layers() → int`

Модификаторы `virtual required const`

Вызывается при запросе количества слоев в [TextureLayered](type-TextureLayered.md).

<a id="entry-2d2c834c3161d7"></a>

### `_get_width() → int`

Модификаторы `virtual required const`

Вызывается при запросе ширины [TextureLayered](type-TextureLayered.md).

<a id="entry-9f76a6f290d84f"></a>

### `_has_mipmaps() → bool`

Модификаторы `virtual required const`

Вызывается при запросе наличия MIP-карт в [TextureLayered](type-TextureLayered.md).

<a id="entry-3701044955c5db"></a>

### `get_format() → int`

[texture.cpp, строка 232](../source/scene/7c01a5400c2180.html#f25)

Модификаторы `const`

Перечисление результата `Image.Format`

Возвращает текущий формат, используемый этой текстурой.

<a id="entry-10d4e9f1e9d273"></a>

### `get_height() → int`

[texture.cpp, строка 250](../source/scene/7c01a5400c2180.html#f28)

Модификаторы `const`

Возвращает высоту текстуры в пикселях. Высота обычно представлена осью Y.

<a id="entry-128c3b31a5e33c"></a>

### `get_layer_data(layer: int) → Image`

[texture.cpp, строка 268](../source/scene/7c01a5400c2180.html#f31)

Модификаторы `const`

Возвращает ресурс [Image](type-Image.md) с данными из указанного `layer`.

<a id="entry-60c8712ddd2477"></a>

### `get_layered_type() → int`

[texture.cpp, строка 238](../source/scene/7c01a5400c2180.html#f26)

Модификаторы `const`

Перечисление результата `TextureLayered.LayeredType`

Возвращает тип [TextureLayered](type-TextureLayered.md). Тип определяет, как осуществляется доступ к данным, при этом кубические карты имеют специальные типы.

<a id="entry-cf42ed903cb87a"></a>

### `get_layers() → int`

[texture.cpp, строка 256](../source/scene/7c01a5400c2180.html#f29)

Модификаторы `const`

Возвращает количество указанных [Image](type-Image.md)-ов.

<a id="entry-6672526777e3a5"></a>

### `get_width() → int`

[texture.cpp, строка 244](../source/scene/7c01a5400c2180.html#f27)

Модификаторы `const`

Возвращает ширину текстуры в пикселях. Ширина обычно представлена осью X.

<a id="entry-184fbb7ef107d8"></a>

### `has_mipmaps() → bool`

[texture.cpp, строка 262](../source/scene/7c01a5400c2180.html#f30)

Модификаторы `const`

Возвращает `true`, если слои сгенерировали MIP-карты.

## Константы и перечисления

<a id="entry-3c8eeafd765197"></a>

### `LAYERED_TYPE_2D_ARRAY`

Значение `0` · Перечисление `LayeredType`

Текстура представляет собой общий массив [Texture2DArray](type-Texture2DArray.md).

<a id="entry-f51ac0505235d1"></a>

### `LAYERED_TYPE_CUBEMAP`

Значение `1` · Перечисление `LayeredType`

Текстура представляет собой [Cubemap](type-Cubemap.md), где каждая сторона находится в своем собственном слое (всего 6).

<a id="entry-011160607f906c"></a>

### `LAYERED_TYPE_CUBEMAP_ARRAY`

Значение `2` · Перечисление `LayeredType`

Текстура представляет собой [CubemapArray](type-CubemapArray.md), где каждая кубическая карта состоит из 6 слоев.

## Реализация в исходниках

- [scene/resources/texture.cpp](../source/scene/7c01a5400c2180.html)
