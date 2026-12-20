# QuadMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PlaneMesh](type-PlaneMesh.md) → [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/QuadMesh.xml)

Класс, представляющий собой квадратную сетку, обращенную к камере.

Класс, представляющий квадрат [PrimitiveMesh](type-PrimitiveMesh.md). Эта плоская сетка не имеет толщины. По умолчанию эта сетка выровнена по осям X и Y; такое вращение больше подходит для использования с материалами для рекламных щитов (billboard). [QuadMesh](type-QuadMesh.md) эквивалентен [PlaneMesh](type-PlaneMesh.md), за исключением того, что его `PlaneMesh.orientation` по умолчанию равен `PlaneMesh.FACE_Z`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [GUI in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2807)
- [2D in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2803)

## Свойства

<a id="entry-210348836050cb"></a>

### `orientation`

Тип `int` · Запись `set_orientation` · Чтение `get_orientation` · Переопределяет `PlaneMesh` · Перечисление `PlaneMesh.Orientation` · По умолчанию `2`

Свойство унаследовано от [PlaneMesh](type-PlaneMesh.md). Здесь приведено значение для QuadMesh.

Направление, в котором смотрит [PlaneMesh](type-PlaneMesh.md).

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · Запись `set_size` · Чтение `get_size` · Переопределяет `PlaneMesh` · По умолчанию `Vector2(1, 1)`

Свойство унаследовано от [PlaneMesh](type-PlaneMesh.md). Здесь приведено значение для QuadMesh.

Размер создаваемой плоскости.

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.h](../source/scene/a5e41baf8134e3.html)
