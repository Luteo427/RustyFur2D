# VisualShaderNodeTransformCompose

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTransformCompose.xml)

Составляет [Transform3D](type-Transform3D.md) из четырех [Vector3](type-Vector3.md)-ов в графе визуального шейдера.

Создает матрицу преобразования 4×4 с использованием четырех векторов типа `vec3`. Каждый вектор — это одна строка в матрице, а последний столбец — это `vec4(0, 0, 0, 1)`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
