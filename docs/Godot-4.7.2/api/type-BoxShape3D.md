# BoxShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoxShape3D.xml)

Трехмерная форма куба, используемая для физического столкновения.

Форма 3D-коробки, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape3D](type-CollisionShape3D.md).
**Производительность:** [BoxShape3D](type-BoxShape3D.md) быстро проверяет столкновения. Он быстрее, чем [CapsuleShape3D](type-CapsuleShape3D.md) и [CylinderShape3D](type-CylinderShape3D.md), но медленнее, чем [SphereShape3D](type-SphereShape3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)
- [3D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2739)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(1, 1, 1)`

Ширина, высота и глубина коробки.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[box_shape_3d.cpp, строка 100](../source/scene/0e07df9f216af3.html#f6)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[box_shape_3d.cpp, строка 107](../source/scene/0e07df9f216af3.html#f7)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/box_shape_3d.cpp](../source/scene/0e07df9f216af3.html)
