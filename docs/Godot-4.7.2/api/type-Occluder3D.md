# Occluder3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Occluder3D.xml)

Ресурс формы окклюдера для использования с отбраковкой окклюзии в [OccluderInstance3D](type-OccluderInstance3D.md).

[Occluder3D](type-Occluder3D.md) хранит форму окклюдера, которую может использовать система отсечения окклюзии движка.
Инструкции по настройке отсечения окклюзии см. в документации [OccluderInstance3D](type-OccluderInstance3D.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Occlusion culling](../manual/tutorials/3d/occlusion_culling.html)

## Методы

<a id="entry-74400ffa03bbb8"></a>

### `get_indices() → PackedInt32Array`

[occluder_instance_3d.cpp, строка 76](../source/scene/fbd06a457f7b1b.html#f3)

Модификаторы `const`

Возвращает индексы вершин фигуры окклюдера.

<a id="entry-6ccb22390afb73"></a>

### `get_vertices() → PackedVector3Array`

[occluder_instance_3d.cpp, строка 72](../source/scene/fbd06a457f7b1b.html#f2)

Модификаторы `const`

Возвращает положения вершин фигуры окклюдера.

## Реализация в исходниках

- [scene/3d/occluder_instance_3d.cpp](../source/scene/fbd06a457f7b1b.html)
