# VisualShaderNodeCubemapParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeTextureParameter](type-VisualShaderNodeTextureParameter.md) → [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeCubemapParameter.xml)

Узел параметра [Cubemap](type-Cubemap.md) для использования в графе визуального шейдера.

Переводится в `uniform samplerCube` на языке шейдеров. Выходное значение может быть использовано как порт для [VisualShaderNodeCubemap](type-VisualShaderNodeCubemap.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
