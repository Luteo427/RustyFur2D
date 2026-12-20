# Node3DGizmo

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Node3DGizmo.xml)

Абстрактный класс для предоставления возможностей редактора для [Node3D](type-Node3D.md).

Этот абстрактный класс помогает связать сцену [Node3D](type-Node3D.md) с классом [EditorNode3DGizmo](type-EditorNode3DGizmo.md), специфичным для редактора.
[Node3DGizmo](type-Node3DGizmo.md) сам по себе не имеет открытого API, обратитесь к `Node3D.add_gizmo` и передайте ему экземпляр [EditorNode3DGizmo](type-EditorNode3DGizmo.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Реализация в исходниках

- [scene/3d/node_3d.cpp](../source/scene/6bc692b96c9e74.html)
- [scene/3d/node_3d.h](../source/scene/aad40ab9647106.html)
