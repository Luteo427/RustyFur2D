# ArrayOccluder3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Occluder3D](type-Occluder3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ArrayOccluder3D.xml)

Трехмерная многоугольная форма для использования с отбраковкой окклюзии в [OccluderInstance3D](type-OccluderInstance3D.md).

[ArrayOccluder3D](type-ArrayOccluder3D.md) хранит произвольную форму 3D-полигона, которая может использоваться системой отсечения окклюзии движка. Это аналогично [ArrayMesh](type-ArrayMesh.md), но для окклюдеров.
Инструкции по настройке отсечения окклюзии см. в документации [OccluderInstance3D](type-OccluderInstance3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Occlusion culling](../manual/tutorials/3d/occlusion_culling.html)

## Методы

<a id="entry-f0d661ed800222"></a>

### `set_arrays(vertices: PackedVector3Array, indices: PackedInt32Array) → void`

[occluder_instance_3d.cpp, строка 150](../source/scene/fbd06a457f7b1b.html#f10)

Устанавливает `indices` и `vertices`, при этом обновляя окончательный окклюдер только один раз после установки обоих значений.

## Свойства

<a id="entry-f4a2ab21f1dd72"></a>

### `indices`

Тип `PackedInt32Array` · Запись `set_indices` · Чтение `get_indices` · По умолчанию `PackedInt32Array()`

Положение индекса окклюдера. Индексы определяют, какие точки из массива `vertices` должны быть нарисованы и в каком порядке.
**Примечание:** Окклюдер всегда обновляется после установки этого значения. Если вы создаете окклюдеры процедурно, рассмотрите возможность использования `set_arrays` вместо этого, чтобы избежать обновления окклюдера дважды при его создании.

<a id="entry-3a27f51ccbe613"></a>

### `vertices`

Тип `PackedVector3Array` · Запись `set_vertices` · Чтение `get_vertices` · По умолчанию `PackedVector3Array()`

Положения вершин окклюдера в локальных 3D-координатах.
**Примечание:** Окклюдер всегда обновляется после установки этого значения. Если вы создаете окклюдеры процедурно, рассмотрите возможность использования `set_arrays` вместо этого, чтобы избежать обновления окклюдера дважды при его создании.

## Дополнительные методы в дампе Windows

<a id="entry-41fbdc3795e459"></a>

### `set_vertices(vertices: PackedVector3Array) → void`

[occluder_instance_3d.cpp, строка 156](../source/scene/fbd06a457f7b1b.html#f11)

Записывает значение свойства `vertices`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe0d37320e71ad"></a>

### `set_indices(indices: PackedInt32Array) → void`

[occluder_instance_3d.cpp, строка 161](../source/scene/fbd06a457f7b1b.html#f12)

Записывает значение свойства `indices`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/3d/occluder_instance_3d.cpp](../source/scene/fbd06a457f7b1b.html)
