# QuadOccluder3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Occluder3D](type-Occluder3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/QuadOccluder3D.xml)

Форма плоской плоскости для использования с отбраковкой окклюзии в [OccluderInstance3D](type-OccluderInstance3D.md).

[QuadOccluder3D](type-QuadOccluder3D.md) хранит форму плоской плоскости, которую может использовать система отсечения окклюзии движка. См. также [PolygonOccluder3D](type-PolygonOccluder3D.md), если вам нужно настроить форму квадрата.
См. документацию [OccluderInstance3D](type-OccluderInstance3D.md) для получения инструкций по настройке отсечения окклюзии.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Occlusion culling](../manual/tutorials/3d/occlusion_culling.html)

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2(1, 1)`

Размер квадрата в 3D-единицах.

## Дополнительные методы в дампе Windows

<a id="entry-cd9b5d090621dc"></a>

### `set_size(size: Vector2) → void`

[occluder_instance_3d.cpp, строка 192](../source/scene/fbd06a457f7b1b.html#f17)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6aa39f0f65aba"></a>

### `get_size() → Vector2`

[occluder_instance_3d.cpp, строка 201](../source/scene/fbd06a457f7b1b.html#f18)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/occluder_instance_3d.cpp](../source/scene/fbd06a457f7b1b.html)
