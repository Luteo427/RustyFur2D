# MultiMeshInstance3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MultiMeshInstance3D.xml)

Узел, который создает [MultiMesh](type-MultiMesh.md).

[MultiMeshInstance3D](type-MultiMeshInstance3D.md) — специализированный узел для создания экземпляров [GeometryInstance3D](type-GeometryInstance3D.md)-ов на основе ресурса [MultiMesh](type-MultiMesh.md). 
Это полезно для оптимизации рендеринга большого количества экземпляров заданной сетки (например, деревьев в лесу или травяных прядей).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using MultiMeshInstance](../manual/tutorials/3d/using_multi_mesh_instance.html)
- [Optimization using MultiMeshes](../manual/tutorials/performance/using_multimesh.html)
- [Animating thousands of fish with MultiMeshInstance](../manual/tutorials/performance/vertex_animation/animating_thousands_of_fish.html)

## Свойства

<a id="entry-8a3f9740128c1c"></a>

### `multimesh`

Тип `MultiMesh` · Запись `set_multimesh` · Чтение `get_multimesh`

Ресурс [MultiMesh](type-MultiMesh.md), который будет использоваться и совместно использоваться всеми экземплярами [MultiMeshInstance3D](type-MultiMeshInstance3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-dc40fa59715384"></a>

### `set_multimesh(multimesh: MultiMesh) → void`

[multimesh_instance_3d.cpp, строка 69](../source/scene/0d0a29ff379e92.html#f4)

Записывает значение свойства `multimesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8554b77fc7b467"></a>

### `get_multimesh() → MultiMesh`

[multimesh_instance_3d.cpp, строка 79](../source/scene/0d0a29ff379e92.html#f5)

Возвращает значение свойства `multimesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/multimesh_instance_3d.cpp](../source/scene/0d0a29ff379e92.html)
