# CylinderShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CylinderShape3D.xml)

Трехмерная цилиндрическая форма, используемая для физического столкновения.

Форма цилиндра 3D, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape3D](type-CollisionShape3D.md).
**Примечание:** Известно несколько ошибок с формами столкновений цилиндров. Вместо этого рекомендуется использовать [CapsuleShape3D](type-CapsuleShape3D.md) или [BoxShape3D](type-BoxShape3D.md).
**Производительность:** [CylinderShape3D](type-CylinderShape3D.md) быстро проверяет столкновения, но медленнее, чем [CapsuleShape3D](type-CapsuleShape3D.md), [BoxShape3D](type-BoxShape3D.md) и [SphereShape3D](type-SphereShape3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)
- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `2.0`

Высота цилиндра.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус цилиндра.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[cylinder_shape_3d.cpp, строка 95](../source/scene/50b0e83d1a8313.html#f4)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[cylinder_shape_3d.cpp, строка 102](../source/scene/50b0e83d1a8313.html#f5)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[cylinder_shape_3d.cpp, строка 106](../source/scene/50b0e83d1a8313.html#f6)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[cylinder_shape_3d.cpp, строка 113](../source/scene/50b0e83d1a8313.html#f7)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/cylinder_shape_3d.cpp](../source/scene/50b0e83d1a8313.html)
