# HeightMapShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/HeightMapShape3D.xml)

Трехмерная карта высот, используемая для моделирования физических столкновений.

Трехмерная карта высот, предназначенная для использования в физике в качестве формы для [CollisionShape3D](type-CollisionShape3D.md). Этот тип чаще всего используется для ландшафта с вершинами, расположенными в сетке фиксированной ширины.
Карта высот представлена в виде двумерной сетки значений высот, которые представляют положение точек сетки по оси Y. Точки сетки расположены на расстоянии 1 единицы друг от друга по осям X и Z, а сетка центрирована в начале координат узла [CollisionShape3D](type-CollisionShape3D.md). Внутри каждый квадрат сетки разделен на два треугольника.
Из-за особенностей карты высот ее нельзя использовать для моделирования нависаний или пещер, что потребовало бы наличия нескольких вершин в одном и том же вертикальном положении. Проемы можно проделать через столкновение, присвоив `@GDScript.NAN` высоте нужных вершин (это поддерживается как в GodotPhysics3D, так и в Jolt Physics). Затем можно вставлять сетки с собственными отдельными коллизиями для создания нависающих элементов, пещер и так далее.
**Производительность:** [HeightMapShape3D](type-HeightMapShape3D.md) быстрее проверяет коллизии, чем [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md), но значительно медленнее, чем примитивные формы, такие как [BoxShape3D](type-BoxShape3D.md).
Форму коллизии карты высот также можно создать, используя ссылку на [Image](type-Image.md):



```gdscript
var heightmap_texture = ResourceLoader.load("res://heightmap_image.exr")
var heightmap_image = heightmap_texture.get_image()
heightmap_image.convert(Image.FORMAT_RF)

var height_min = 0.0
var height_max = 10.0

update_map_data_from_image(heightmap_image, height_min, height_max)
```



**Примечание:** Если вам нужно использовать интервал, отличный от 1 единицы, вы можете настроить `Node3D.scale` фигуры. Однако имейте в виду, что GodotPhysics3D не поддерживает неравномерное масштабирование: вам потребуется масштабировать ось Y на ту же величину, что и оси X и Z, а это значит, что значения в `map_data` должны быть предварительно масштабированы на величину, обратную этому масштабу. Также обратите внимание, что GodotPhysics3D вообще не поддерживает масштабирование для динамических тел (то есть, незамороженных узлов [RigidBody3D](type-RigidBody3D.md)); чтобы использовать масштабированный [HeightMapShape3D](type-HeightMapShape3D.md) с ними, вам потребуется использовать Jolt Physics.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-2b3fd72bd6f85c"></a>

### `get_max_height() → float`

[height_map_shape_3d.cpp, строка 245](../source/scene/58f8228a8bbcaf.html#f11)

Модификаторы `const`

Возвращает наибольшее значение высоты, найденное в `map_data`. Пересчитывает только при изменении `map_data`.

<a id="entry-7376a43486a605"></a>

### `get_min_height() → float`

[height_map_shape_3d.cpp, строка 241](../source/scene/58f8228a8bbcaf.html#f10)

Модификаторы `const`

Возвращает наименьшее значение высоты, найденное в `map_data`. Пересчитывает только при изменении `map_data`.

<a id="entry-da70b33a8d3679"></a>

### `update_map_data_from_image(image: Image, height_min: float, height_max: float) → void`

[height_map_shape_3d.cpp, строка 249](../source/scene/58f8228a8bbcaf.html#f12)

Обновляет `map_data` данными, считанными из ссылки [Image](type-Image.md). Автоматически изменяет размер карты высот `map_width` и `map_depth` для соответствия полной ширине и высоте изображения.
Изображение должно быть в `Image.FORMAT_RF` (32 бита), `Image.FORMAT_RH` (16 бит) или `Image.FORMAT_R8` (8 бит).
Каждый пиксель изображения считывается как число с плавающей точкой в диапазоне от `0.0` (черный пиксель) до `1.0` (белый пиксель). Это значение диапазона переназначается на `height_min` и `height_max` для формирования окончательного значения высоты.
**Примечание:** Рекомендуется использовать карту высот с 16-битными или 32-битными данными, сохраненными в формате EXR или HDR. Использование 8-битных данных о высоте или формата, подобного PNG, который Godot импортирует как 8-битный, приведет к созданию террасного рельефа.

## Свойства

<a id="entry-a55ad32e026fc9"></a>

### `map_data`

Тип `PackedFloat32Array` · Запись `set_map_data` · Чтение `get_map_data` · По умолчанию `PackedFloat32Array(0, 0, 0, 0)`

Данные карты высот. Размер массива должен быть равен `map_width` умноженному на `map_depth`.

<a id="entry-06967ae351be8c"></a>

### `map_depth`

Тип `int` · Запись `set_map_depth` · Чтение `get_map_depth` · По умолчанию `2`

Количество вершин в глубине карты высот. Изменение этого параметра приведет к изменению размера `map_data`.

<a id="entry-204494b4c00843"></a>

### `map_width`

Тип `int` · Запись `set_map_width` · Чтение `get_map_width` · По умолчанию `2`

Количество вершин в ширине карты высот. Изменение этого параметра приведет к изменению размера `map_data`.

## Дополнительные методы в дампе Windows

<a id="entry-f3ee508887d467"></a>

### `set_map_width(width: int) → void`

[height_map_shape_3d.cpp, строка 158](../source/scene/58f8228a8bbcaf.html#f4)

Записывает значение свойства `map_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a833e4fbb868bf"></a>

### `get_map_width() → int`

[height_map_shape_3d.cpp, строка 178](../source/scene/58f8228a8bbcaf.html#f5)

Возвращает значение свойства `map_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0ef6c67996f07"></a>

### `set_map_depth(height: int) → void`

[height_map_shape_3d.cpp, строка 182](../source/scene/58f8228a8bbcaf.html#f6)

Записывает значение свойства `map_depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6f7add57cbf5ad"></a>

### `get_map_depth() → int`

[height_map_shape_3d.cpp, строка 202](../source/scene/58f8228a8bbcaf.html#f7)

Возвращает значение свойства `map_depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-888cdd9da83ef9"></a>

### `set_map_data(data: PackedFloat32Array) → void`

[height_map_shape_3d.cpp, строка 206](../source/scene/58f8228a8bbcaf.html#f8)

Записывает значение свойства `map_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-90667b4e8d8d19"></a>

### `get_map_data() → PackedFloat32Array`

[height_map_shape_3d.cpp, строка 237](../source/scene/58f8228a8bbcaf.html#f9)

Возвращает значение свойства `map_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/height_map_shape_3d.cpp](../source/scene/58f8228a8bbcaf.html)
