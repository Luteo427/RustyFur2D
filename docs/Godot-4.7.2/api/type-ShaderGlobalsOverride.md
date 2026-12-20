# ShaderGlobalsOverride

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ShaderGlobalsOverride.xml)

Узел, используемый для переопределения значений глобальных параметров шейдера в сцене.

Подобно тому, как узел [WorldEnvironment](type-WorldEnvironment.md) может использоваться для переопределения среды при загрузке определенной сцены, [ShaderGlobalsOverride](type-ShaderGlobalsOverride.md) может использоваться для временного переопределения глобальных параметров шейдера. После удаления узла восстанавливаются общепроектные значения глобальных параметров шейдера. Для получения дополнительной информации см. методы [RenderingServer](type-RenderingServer.md) `global_shader_parameter_*`.
**Примечание:** Для каждой сцены можно использовать только один узел [ShaderGlobalsOverride](type-ShaderGlobalsOverride.md). Если в дереве сцены есть более одного узла [ShaderGlobalsOverride](type-ShaderGlobalsOverride.md), будет учитываться только первый узел (в порядке дерева).
**Примечание:** Все узлы [ShaderGlobalsOverride](type-ShaderGlobalsOverride.md) становятся частью группы `"shader_overrides_group"` при добавлении в дерево сцены. Текущий активный узел [ShaderGlobalsOverride](type-ShaderGlobalsOverride.md) также имеет добавленную к нему группу `"shader_overrides_group_active"`. Вы можете использовать это, чтобы проверить, какой узел [ShaderGlobalsOverride](type-ShaderGlobalsOverride.md) в данный момент активен.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Shading language](../manual/tutorials/shaders/shader_reference/shading_language.html)

## Реализация в исходниках

- [scene/main/shader_globals_override.cpp](../source/scene/3fedeb72b629b9.html)
