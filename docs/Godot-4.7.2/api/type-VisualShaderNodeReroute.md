# VisualShaderNodeReroute

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeReroute.xml)

Узел, позволяющий перенаправить соединение в графе визуального шейдера.

Автоматически адаптирует тип порта к типу входящего соединения и обеспечивает допустимые соединения.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-0c38d1199b9b93"></a>

### `get_port_type() → int`

[visual_shader_nodes.h, строка 3178](../source/modules/1efb68b592e96c.html#f48)

Модификаторы `const`

Перечисление результата `VisualShaderNode.PortType`

Возвращает тип порта узла перенаправления.

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
