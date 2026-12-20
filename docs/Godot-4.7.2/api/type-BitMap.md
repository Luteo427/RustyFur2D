# BitMap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BitMap.xml)

Логическая матрица.

Двумерный массив логических значений можно использовать для эффективного хранения двоичной матрицы (каждый элемент матрицы занимает только один бит) и запроса значений с использованием естественных декартовых координат.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-75b11cd7dd4e3a"></a>

### `convert_to_image() → Image`

[bit_map.cpp, строка 670](../source/scene/2ecbb2d2f2492b.html#f21)

Модификаторы `const`

Возвращает изображение того же размера, что и растровое изображение, и с `Image.Format` типа `Image.FORMAT_L8`. `true` битов растрового изображения преобразуются в белые пиксели, а `false` битов — в черные.

<a id="entry-6aa303ae64a32f"></a>

### `create(size: Vector2i) → void`

[bit_map.cpp, строка 36](../source/scene/2ecbb2d2f2492b.html#f0)

Создает растровое изображение указанного размера, заполненное `false`.

<a id="entry-b8adeaa4917e7f"></a>

### `create_from_image_alpha(image: Image, threshold: float = 0.1) → void`

[bit_map.cpp, строка 51](../source/scene/2ecbb2d2f2492b.html#f1)

Создает растровое изображение, которое соответствует заданным размерам изображения. Каждому элементу растрового изображения присваивается значение `false`, если альфа-значение изображения в этой позиции равно `threshold` или меньше, и `true` в противном случае.

<a id="entry-1fe4b03a005d43"></a>

### `get_bit(x: int, y: int) → bool`

[bit_map.cpp, строка 142](../source/scene/2ecbb2d2f2492b.html#f7)

Модификаторы `const`

Возвращает значение растрового изображения в указанной позиции.

<a id="entry-be28af71293161"></a>

### `get_bitv(position: Vector2i) → bool`

[bit_map.cpp, строка 138](../source/scene/2ecbb2d2f2492b.html#f6)

Модификаторы `const`

Возвращает значение растрового изображения в указанной позиции.

<a id="entry-d35ee42b7740da"></a>

### `get_size() → Vector2i`

[bit_map.cpp, строка 153](../source/scene/2ecbb2d2f2492b.html#f8)

Модификаторы `const`

Возвращает размеры изображения.

<a id="entry-842dbd41623dad"></a>

### `get_true_bit_count() → int`

[bit_map.cpp, строка 94](../source/scene/2ecbb2d2f2492b.html#f3)

Модификаторы `const`

Возвращает количество элементов растрового изображения, для которых установлено значение `true`.

<a id="entry-7884760c3340b1"></a>

### `grow_mask(pixels: int, rect: Rect2i) → void`

[bit_map.cpp, строка 554](../source/scene/2ecbb2d2f2492b.html#f17)

Применяет морфологическое расширение или эрозию к битовой карте. Если `pixels` положительный, к битовой карте применяется расширение. Если `pixels` отрицательный, к битовой карте применяется эрозия. `rect` определяет область, к которой применяется морфологическая операция. Пиксели, расположенные за пределами `rect`, не затрагиваются `grow_mask`.

<a id="entry-b0f606aa3f887a"></a>

### `opaque_to_polygons(rect: Rect2i, epsilon: float = 2.0) → PackedVector2Array[]`

Модификаторы `const`

Создает [Array](type-Array.md) полигонов, покрывающих прямоугольную часть битовой карты. Он использует алгоритм марширующих квадратов, за которым следует сокращение числа вершин по Рамеру-Дугласу-Пейкеру (RDP). Каждый полигон описывается как [PackedVector2Array](type-PackedVector2Array.md) его вершин.
Чтобы получить полигоны, покрывающие всю битовую карту, передайте:


```
Rect2(Vector2(), get_size())
```


`epsilon` передается в RDP для управления точностью покрытия битовой карты полигонами: более низкий `epsilon` соответствует большему количеству точек в полигонах.

<a id="entry-f90be61c4ba003"></a>

### `resize(new_size: Vector2i) → void`

[bit_map.cpp, строка 643](../source/scene/2ecbb2d2f2492b.html#f20)

Изменяет размер изображения до `new_size`.

<a id="entry-827ab1ea4548d3"></a>

### `set_bit(x: int, y: int, bit: bool) → void`

[bit_map.cpp, строка 119](../source/scene/2ecbb2d2f2492b.html#f5)

Устанавливает элемент растрового изображения в указанной позиции в указанное значение.

<a id="entry-beb8eca4e086a5"></a>

### `set_bit_rect(rect: Rect2i, bit: bool) → void`

[bit_map.cpp, строка 71](../source/scene/2ecbb2d2f2492b.html#f2)

Устанавливает прямоугольную часть растрового изображения на указанное значение.

<a id="entry-be1e27254c9dd9"></a>

### `set_bitv(position: Vector2i, bit: bool) → void`

[bit_map.cpp, строка 115](../source/scene/2ecbb2d2f2492b.html#f4)

Устанавливает элемент растрового изображения в указанной позиции в указанное значение.

## Реализация в исходниках

- [scene/resources/bit_map.cpp](../source/scene/2ecbb2d2f2492b.html)
