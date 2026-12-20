# VisualShaderNodeVectorRefract

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeVectorBase](type-VisualShaderNodeVectorBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVectorRefract.xml)

Возвращает вектор, указывающий направление преломления. Для использования в графе визуального шейдера.

Переводится как `refract(I, N, eta)` на языке шейдеров, где `I` — вектор падения, `N` — вектор нормали, а `eta` — отношение показателей преломления.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
