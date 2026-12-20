# VisualShaderNodeParticleOutput

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeOutput](type-VisualShaderNodeOutput.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParticleOutput.xml)

Узел визуального шейдера, который определяет выходные значения для испускания частиц.

Этот узел определяет, как испускаются частицы. Он позволяет настраивать, например, положение и скорость. Доступные порты различаются в зависимости от того, в какой функции находится этот узел (запуск, процесс, столкновение) и включены ли пользовательские данные.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.cpp](../source/modules/7a20c6972d9c7a.html)
