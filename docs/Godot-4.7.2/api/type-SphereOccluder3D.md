# SphereOccluder3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Occluder3D](type-Occluder3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SphereOccluder3D.xml)

Сферическая форма для использования с отсечением окклюзии в [OccluderInstance3D](type-OccluderInstance3D.md).

[SphereOccluder3D](type-SphereOccluder3D.md) хранит сферическую форму, которая может быть использована системой отсечения окклюзии движка.
См. документацию [OccluderInstance3D](type-OccluderInstance3D.md) для инструкций по настройке отсечения окклюзии.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Occlusion culling](../manual/tutorials/3d/occlusion_culling.html)

## Свойства

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `1.0`

Радиус сферы в 3D единицах.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[occluder_instance_3d.cpp, строка 302](../source/scene/fbd06a457f7b1b.html#f29)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[occluder_instance_3d.cpp, строка 311](../source/scene/fbd06a457f7b1b.html#f30)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/occluder_instance_3d.cpp](../source/scene/fbd06a457f7b1b.html)
