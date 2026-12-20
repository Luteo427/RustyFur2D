# VisualShaderNodeVectorDecompose

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeVectorBase](type-VisualShaderNodeVectorBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVectorDecompose.xml)

Разлагает вектор [Vector2](type-Vector2.md), [Vector3](type-Vector3.md) или 4D-вектор (представленный как [Quaternion](type-Quaternion.md)) на скаляры в графе визуального шейдера.

Принимает `vec2`, `vec3` или `vec4` и разлагает его на скалярные значения, которые можно использовать как отдельные выходные данные.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
