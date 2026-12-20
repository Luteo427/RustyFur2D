# Shader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Shader.xml)

Шейдер, реализованный на языке шейдеров Godot.

Пользовательская программа шейдера, реализованная на языке шейдеров Godot, сохраненная с расширением `.gdshader`.
Этот класс используется [ShaderMaterial](type-ShaderMaterial.md) и позволяет вам писать собственное пользовательское поведение для рендеринга визуальных элементов или обновления информации о частицах. Подробное объяснение и использование см. в руководствах, ссылки на которые приведены ниже.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Shaders documentation index](../manual/tutorials/shaders/index.html)

## Методы

<a id="entry-6d18b6623eab8f"></a>

### `get_default_texture_parameter(name: StringName, index: int = 0) → Texture`

[shader.cpp, строка 245](../source/scene/067f83187419fe.html#f12)

Модификаторы `const`

Возвращает текстуру, которая установлена по умолчанию для указанного параметра.
**Примечание:** `name` должно точно соответствовать имени униформы в коде.
**Примечание:** Если используется массив сэмплера, используйте `index` для доступа к указанной текстуре.

<a id="entry-dc88662f459981"></a>

### `get_mode() → int`

[shader.cpp, строка 52](../source/scene/067f83187419fe.html#f0)

Модификаторы `const`

Перечисление результата `Shader.Mode`

Возвращает режим шейдера для шейдера.

<a id="entry-853a89f1480d52"></a>

### `get_shader_uniform_list(get_groups: bool = false) → Array`

[shader.cpp, строка 154](../source/scene/067f83187419fe.html#f9)

Возвращает список шейдерных униформ, которые могут быть назначены [ShaderMaterial](type-ShaderMaterial.md), для использования с `ShaderMaterial.set_shader_parameter` и `ShaderMaterial.get_shader_parameter`. Возвращаемые параметры содержатся в словарях в формате, аналогичном возвращаемым `Object.get_property_list`.
Если аргумент `get_groups` равен `true`, подсказки по группировке параметров также включаются в список.

<a id="entry-1a5f51f0416056"></a>

### `inspect_native_shader_code() → void`

[shader.cpp, строка 146](../source/scene/067f83187419fe.html#f8)

Доступно только при запуске в редакторе. Открывает всплывающее окно, визуализирующее сгенерированный код шейдера, включая все варианты и внутренний код шейдера. См. также `Material.inspect_native_shader_code`.

<a id="entry-5ce425e722ade5"></a>

### `set_default_texture_parameter(name: StringName, texture: Texture, index: int = 0) → void`

[shader.cpp, строка 222](../source/scene/067f83187419fe.html#f11)

Устанавливает текстуру по умолчанию для использования с униформой текстуры. По умолчанию используется текстура, если в [ShaderMaterial](type-ShaderMaterial.md) не задана текстура.
**Примечание:** `name` должно точно соответствовать имени униформы текстуры в коде.
**Примечание:** Если используется массив сэмплера, используйте `index` для доступа к указанной текстуре.

## Свойства

<a id="entry-f1199931f696be"></a>

### `code`

Тип `String` · Запись `set_code` · Чтение `get_code` · По умолчанию `""`

Возвращает код шейдера в том виде, в котором его написал пользователь, а не полный сгенерированный код, используемый внутри.

## Константы и перечисления

<a id="entry-dca2d10a2b98d2"></a>

### `MODE_SPATIAL`

Значение `0` · Перечисление `Mode`

Режим, используемый для отрисовки всех 3D-объектов.

<a id="entry-fa6acf121628df"></a>

### `MODE_CANVAS_ITEM`

Значение `1` · Перечисление `Mode`

Режим, используемый для рисования всех 2D-объектов.

<a id="entry-e141e2928035f0"></a>

### `MODE_PARTICLES`

Значение `2` · Перечисление `Mode`

Режим, используемый для расчета информации о частицах на основе каждой частицы. Не используется для рисования.

<a id="entry-350ef871b36cb8"></a>

### `MODE_SKY`

Значение `3` · Перечисление `Mode`

Режим, используемый для рисования неба. Работает только с шейдерами, прикрепленными к объектам [Sky](type-Sky.md).

<a id="entry-c60ecf52ac1a92"></a>

### `MODE_FOG`

Значение `4` · Перечисление `Mode`

Режим, используемый для настройки цвета и плотности эффекта объемного тумана.

<a id="entry-d09f85a2aa81ac"></a>

### `MODE_TEXTURE_BLIT`

Значение `5` · Перечисление `Mode`

Режим используется для прорисовки ресурсов DrawableTexture с помощью blit вызовов.

## Дополнительные методы в дампе Windows

<a id="entry-3f09dc035389ea"></a>

### `set_code(code: String) → void`

[shader.cpp, строка 87](../source/scene/067f83187419fe.html#f6)

Записывает значение свойства `code`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fbc8f691f0b11f"></a>

### `get_code() → String`

[shader.cpp, строка 141](../source/scene/067f83187419fe.html#f7)

Возвращает значение свойства `code`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/shader.compat.inc](../source/scene/990f9901aa05db.html)
- [scene/resources/shader.cpp](../source/scene/067f83187419fe.html)
