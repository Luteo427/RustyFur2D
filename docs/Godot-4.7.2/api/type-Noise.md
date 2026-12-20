# Noise

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/noise/doc_classes/Noise.xml)

Абстрактный базовый класс для генераторов шума.

Этот класс определяет интерфейс для библиотек генерации шума, от которых можно наследовать.
Реализация по умолчанию `get_seamless_image` предоставляется для библиотек, которые не предоставляют бесшовный шум. Эта функция запрашивает более крупное изображение из метода `get_image`, переворачивает квадранты изображения, затем использует полосы дополнительной ширины для смешивания по швам.
Наследование классов шума может опционально переопределять эту функцию для предоставления более оптимального алгоритма.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-0a689f1c3bd235"></a>

### `get_image(width: int, height: int, invert: bool = false, in_3d_space: bool = false, normalize: bool = true) → Image`

[noise.cpp, строка 169](../source/modules/28779b7aebcf6a.html#f6)

Модификаторы `const`

Возвращает [Image](type-Image.md), содержащий значения 2D-шума.
**Примечание:** Если `normalize` установлен на `false`, реализация по умолчанию ожидает, что генератор шума вернет значения в диапазоне от `-1.0` до `1.0`.

<a id="entry-4bb2fe184eda16"></a>

### `get_image_3d(width: int, height: int, depth: int, invert: bool = false, normalize: bool = true) → Image[]`

[noise.cpp, строка 177](../source/modules/28779b7aebcf6a.html#f7)

Модификаторы `const`

Возвращает [Array](type-Array.md) из [Image](type-Image.md), содержащих значения 3D-шума для использования с `ImageTexture3D.create`.
**Примечание:** Если `normalize` установлен на `false`, реализация по умолчанию ожидает, что генератор шума вернет значения в диапазоне от `-1.0` до `1.0`.

<a id="entry-7e1a8d6a454e3f"></a>

### `get_noise_1d(x: float) → float`

Модификаторы `const`

Возвращает значение одномерного шума в заданной координате (x).

<a id="entry-a688d6d7a7e548"></a>

### `get_noise_2d(x: float, y: float) → float`

Модификаторы `const`

Возвращает значение 2D-шума в указанной позиции.

<a id="entry-9717ae7a7f4505"></a>

### `get_noise_2dv(v: Vector2) → float`

Модификаторы `const`

Возвращает значение 2D-шума в указанной позиции.

<a id="entry-27621027d855e5"></a>

### `get_noise_3d(x: float, y: float, z: float) → float`

Модификаторы `const`

Возвращает значение 3D-шума в указанной позиции.

<a id="entry-18dbc8213f2173"></a>

### `get_noise_3dv(v: Vector3) → float`

Модификаторы `const`

Возвращает значение 3D-шума в указанной позиции.

<a id="entry-c9c44e2d2961fd"></a>

### `get_seamless_image(width: int, height: int, invert: bool = false, in_3d_space: bool = false, skirt: float = 0.1, normalize: bool = true) → Image`

[noise.cpp, строка 57](../source/modules/28779b7aebcf6a.html#f1)

Модификаторы `const`

Возвращает [Image](type-Image.md), содержащий бесшовные значения 2D-шума.
**Примечание:** Если `normalize` установлен на `false`, реализация по умолчанию ожидает, что генератор шума вернет значения в диапазоне от `-1.0` до `1.0`.

<a id="entry-1d3abefa0ca1bf"></a>

### `get_seamless_image_3d(width: int, height: int, depth: int, invert: bool = false, skirt: float = 0.1, normalize: bool = true) → Image[]`

[noise.cpp, строка 65](../source/modules/28779b7aebcf6a.html#f2)

Модификаторы `const`

Возвращает [Array](type-Array.md) из [Image](type-Image.md), содержащих бесшовные значения 3D-шума для использования с `ImageTexture3D.create`.
**Примечание:** Если `normalize` установлен на `false`, реализация по умолчанию ожидает, что генератор шума вернет значения в диапазоне от `-1.0` до `1.0`.

## Реализация в исходниках

- [modules/noise/noise.cpp](../source/modules/28779b7aebcf6a.html)
- [modules/noise/noise.h](../source/modules/952976235704ca.html)
