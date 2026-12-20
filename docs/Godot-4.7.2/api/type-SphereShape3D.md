# SphereShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SphereShape3D.xml)

Форма 3D сферы, используемая для физических столкновений.

Форма 3D сферы, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape3D](type-CollisionShape3D.md).
**Производительность:** [SphereShape3D](type-SphereShape3D.md) быстро проверяет коллизии. Он быстрее, чем [BoxShape3D](type-BoxShape3D.md), [CapsuleShape3D](type-CapsuleShape3D.md) и [CylinderShape3D](type-CylinderShape3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)

## Свойства

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус сферы. Диаметр формы вдвое больше радиуса.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[sphere_shape_3d.cpp, строка 86](../source/scene/61532aab133712.html#f4)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[sphere_shape_3d.cpp, строка 93](../source/scene/61532aab133712.html#f5)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/sphere_shape_3d.cpp](../source/scene/61532aab133712.html)
