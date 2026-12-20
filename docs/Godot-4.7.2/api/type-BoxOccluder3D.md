# BoxOccluder3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Occluder3D](type-Occluder3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoxOccluder3D.xml)

Кубовидная форма для использования с отбраковкой окклюзии в [OccluderInstance3D](type-OccluderInstance3D.md).

[BoxOccluder3D](type-BoxOccluder3D.md) хранит кубоидную форму, которую может использовать система отсечения окклюзии движка.
Инструкции по настройке отсечения окклюзии см. в документации [OccluderInstance3D](type-OccluderInstance3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Occlusion culling](../manual/tutorials/3d/occlusion_culling.html)

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(1, 1, 1)`

Размер коробки в 3D-единицах.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[occluder_instance_3d.cpp, строка 236](../source/scene/fbd06a457f7b1b.html#f23)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[occluder_instance_3d.cpp, строка 245](../source/scene/fbd06a457f7b1b.html#f24)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/occluder_instance_3d.cpp](../source/scene/fbd06a457f7b1b.html)
