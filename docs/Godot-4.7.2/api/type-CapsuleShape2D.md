# CapsuleShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CapsuleShape2D.xml)

Форма 2D-капсулы, используемая для физического столкновения.

Форма капсулы 2D, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape2D](type-CollisionShape2D.md).
**Производительность:** [CapsuleShape2D](type-CapsuleShape2D.md) быстро проверяет столкновения, но медленнее, чем [RectangleShape2D](type-RectangleShape2D.md) и [CircleShape2D](type-CircleShape2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `30.0`

Полная высота капсулы, включая полукруги.
**Примечание:** `height` капсулы должна быть как минимум вдвое больше `radius`. В противном случае капсула становится круглой. Если `height` меньше удвоенного `radius`, свойства корректируются до допустимого значения.

<a id="entry-1006f770c94af0"></a>

### `mid_height`

Тип `float` · Запись `set_mid_height` · Чтение `get_mid_height`

Высота капсулы, исключая полукруги. Это высота центральной прямоугольной части в середине капсулы, и это расстояние между центрами двух полукругов. Это оболочка для `height`.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `10.0`

Радиус капсулы.
**Примечание:** `radius` капсулы не может быть больше половины её `height`. В противном случае капсула становится круглой. Если `radius` больше половины `height`, свойства корректируются до допустимого значения.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[capsule_shape_2d.cpp, строка 62](../source/scene/ee87c0e106259e.html#f3)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[capsule_shape_2d.cpp, строка 74](../source/scene/ee87c0e106259e.html#f4)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[capsule_shape_2d.cpp, строка 78](../source/scene/ee87c0e106259e.html#f5)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[capsule_shape_2d.cpp, строка 90](../source/scene/ee87c0e106259e.html#f6)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-25554b258243ff"></a>

### `set_mid_height(mid_height: float) → void`

[capsule_shape_2d.cpp, строка 94](../source/scene/ee87c0e106259e.html#f7)

Записывает значение свойства `mid_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-69093e1029cf2c"></a>

### `get_mid_height() → float`

[capsule_shape_2d.cpp, строка 100](../source/scene/ee87c0e106259e.html#f8)

Возвращает значение свойства `mid_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/capsule_shape_2d.cpp](../source/scene/ee87c0e106259e.html)
