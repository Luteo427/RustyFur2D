# VisualShaderNodeGlobalExpression

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeExpression](type-VisualShaderNodeExpression.md) → [VisualShaderNodeGroupBase](type-VisualShaderNodeGroupBase.md) → [VisualShaderNodeResizableBase](type-VisualShaderNodeResizableBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeGlobalExpression.xml)

Пользовательское выражение графа глобального визуального шейдера, написанное на языке шейдеров Godot.

Пользовательское выражение Godot Shader Language, которое размещается поверх сгенерированного шейдера. Вы можете разместить различные определения функций внутри для последующего вызова в [VisualShaderNodeExpression](type-VisualShaderNodeExpression.md)s (которые внедряются в основные функции шейдера). Вы также можете объявлять variationings, uniforms и глобальные константы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
