# VisualShaderNodeFaceForward

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeVectorBase](type-VisualShaderNodeVectorBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeFaceForward.xml)

Возвращает вектор, который указывает в том же направлении, что и опорный вектор в графе визуального шейдера.

Переводится в `faceforward(N, I, Nref)` на языке шейдеров. Функция имеет три векторных параметра: `N`, вектор для ориентации, `I`, вектор инцидента и `Nref`, опорный вектор. Если скалярное произведение `I` и `Nref` меньше нуля, возвращаемое значение равно `N`. В противном случае возвращается `-N`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
