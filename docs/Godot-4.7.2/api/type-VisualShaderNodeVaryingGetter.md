# VisualShaderNodeVaryingGetter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeVarying](type-VisualShaderNodeVarying.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVaryingGetter.xml)

Узел визуального шейдера, который получает значение переменной.

Выводит значение переменной, определенной в шейдере. Сначала необходимо создать переменную, который можно использовать в данной функции, например, переменная Getter в Fragment shader требует переменную с режимом, установленным на `VisualShader.VARYING_MODE_VERTEX_TO_FRAG_LIGHT`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
- [modules/visual_shader/visual_shader.h](../source/modules/d97ec04b4ad085.html)
