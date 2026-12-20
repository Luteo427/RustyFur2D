# ShaderMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ShaderMaterial.xml)

Материал, определенный пользовательской программой [Shader](type-Shader.md) и значениями ее параметров шейдера.

Материал, который использует пользовательскую программу [Shader](type-Shader.md) для рендеринга визуальных элементов (эл. холста, сеток, неба, тумана) или для обработки частиц. По сравнению с другими материалами [ShaderMaterial](type-ShaderMaterial.md) обеспечивает более глубокий контроль над сгенерированным кодом шейдера. Для получения дополнительной информации см. индекс документации шейдеров ниже.
Несколько [ShaderMaterial](type-ShaderMaterial.md) могут использовать один и тот же шейдер и настраивать разные значения для униформ шейдера.
**Примечание:** Из соображений производительности сигнал `Resource.changed` выдается только при изменении `Resource.resource_name`. Только в редакторе он также выдается при изменении `shader`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Shaders documentation index](../manual/tutorials/shaders/index.html)

## Методы

<a id="entry-18f6ead7dd0763"></a>

### `get_shader_parameter(param: StringName) → Variant`

[material.cpp, строка 453](../source/scene/28012627e073e8.html#f25)

Модификаторы `const`

Возвращает текущее значение, установленное для данного материала униформы в шейдере.

<a id="entry-93f1694e66cc1d"></a>

### `set_shader_parameter(param: StringName, value: Variant) → void`

[material.cpp, строка 419](../source/scene/28012627e073e8.html#f24)

Изменяет значение, установленное для этого материала униформы в шейдере.
**Примечание:** `param` чувствителен к регистру и должен точно соответствовать имени униформы в коде (а не имени, написанному с заглавной буквы в инспекторе).
**Примечание:** Изменения в униформе шейдера будут действовать на всех экземплярах, использующих этот [ShaderMaterial](type-ShaderMaterial.md). Чтобы этого избежать, используйте униформы для каждого экземпляра с помощью `CanvasItem.set_instance_shader_parameter`, `GeometryInstance3D.set_instance_shader_parameter` или дублируйте ресурс [ShaderMaterial](type-ShaderMaterial.md) с помощью `Resource.duplicate`. Униформы для каждого экземпляра обеспечивают лучшее повторное использование шейдера и, следовательно, работают быстрее, поэтому их следует предпочитать дублированию [ShaderMaterial](type-ShaderMaterial.md), когда это возможно.

## Свойства

<a id="entry-d914d76a2dd60a"></a>

### `shader`

Тип `Shader` · Запись `set_shader` · Чтение `get_shader`

Программа [Shader](type-Shader.md), использованная для рендеринга этого материала.

## Дополнительные методы в дампе Windows

<a id="entry-164e3e4c3d24e3"></a>

### `set_shader(shader: Shader) → void`

[material.cpp, строка 387](../source/scene/28012627e073e8.html#f22)

Записывает значение свойства `shader`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-948a79fb10b545"></a>

### `get_shader() → Shader`

[material.cpp, строка 415](../source/scene/28012627e073e8.html#f23)

Возвращает значение свойства `shader`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/material.cpp](../source/scene/28012627e073e8.html)
