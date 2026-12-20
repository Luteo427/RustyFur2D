# OpenXRVisibilityMask

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRVisibilityMask.xml)

Рисует стерео-маску корректной видимости.

Маска видимости позволяет нам затемнить часть результата рендеринга, которая невидима из-за искажения объектива.
Поскольку она рендерится первой, она предотвращает обработку фрагментов с дорогими расчетами освещения, поскольку они отбрасываются при z-проверке.

core · Создание экземпляра через ClassDB доступно

## Реализация в исходниках

- [modules/openxr/scene/openxr_visibility_mask.cpp](../source/modules/c1bdff80f17bf4.html)
