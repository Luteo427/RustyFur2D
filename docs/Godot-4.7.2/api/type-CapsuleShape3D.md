# CapsuleShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CapsuleShape3D.xml)

Форма 3D-капсулы, используемая для физического столкновения.

Форма капсулы 3D, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape3D](type-CollisionShape3D.md).
**Производительность:** [CapsuleShape3D](type-CapsuleShape3D.md) быстро проверяет столкновения. Он быстрее, чем [CylinderShape3D](type-CylinderShape3D.md), но медленнее, чем [SphereShape3D](type-SphereShape3D.md) и [BoxShape3D](type-BoxShape3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `2.0`

Полная высота капсулы, включая полусферы.
**Примечание:** `height` капсулы должна быть как минимум вдвое больше `radius`. В противном случае капсула станет сферической. Если `height` меньше удвоенного `radius`, свойства корректируются до допустимого значения.

<a id="entry-1006f770c94af0"></a>

### `mid_height`

Тип `float` · Запись `set_mid_height` · Чтение `get_mid_height`

Высота капсулы, исключая полусферы. Это высота центральной цилиндрической части в середине капсулы, и это расстояние между центрами двух полусфер. Это оболочка для `height`.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус капсулы.
**Примечание:** `radius` капсулы не может быть больше половины её `height`. В противном случае капсула становится сферической. Если `radius` больше половины `height`, свойства корректируются до допустимого значения.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[capsule_shape_3d.cpp, строка 102](../source/scene/71d443c0cfb514.html#f4)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[capsule_shape_3d.cpp, строка 112](../source/scene/71d443c0cfb514.html#f5)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[capsule_shape_3d.cpp, строка 116](../source/scene/71d443c0cfb514.html#f6)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[capsule_shape_3d.cpp, строка 126](../source/scene/71d443c0cfb514.html#f7)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-25554b258243ff"></a>

### `set_mid_height(mid_height: float) → void`

[capsule_shape_3d.cpp, строка 130](../source/scene/71d443c0cfb514.html#f8)

Записывает значение свойства `mid_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-69093e1029cf2c"></a>

### `get_mid_height() → float`

[capsule_shape_3d.cpp, строка 137](../source/scene/71d443c0cfb514.html#f9)

Возвращает значение свойства `mid_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/capsule_shape_3d.cpp](../source/scene/71d443c0cfb514.html)
