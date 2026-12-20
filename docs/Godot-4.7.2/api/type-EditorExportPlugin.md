# EditorExportPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorExportPlugin.xml)

Скрипт, который выполняется при экспорте проекта.

Плагины [EditorExportPlugin](type-EditorExportPlugin.md) автоматически вызываются при каждом экспорте проекта пользователем. Они позволяют изменять сцены и ресурсы во время экспорта проекта в зависимости от заданных тегов [Feature Tags](../manual/tutorials/export/feature_tags.html). Для каждого плагина метод `_export_begin` вызывается в начале процесса экспорта, а затем `_export_file` вызывается для каждого экспортированного файла.
Зарегистрируйте плагин [EditorExportPlugin](type-EditorExportPlugin.md), создав новый плагин [EditorPlugin](type-EditorPlugin.md) и вызвав его метод `EditorPlugin.add_export_plugin`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Export Android plugins](../manual/tutorials/platform/android/android_plugin.html)

## Методы

<a id="entry-0b33dc4bd536cb"></a>

### `_begin_customize_resources(platform: EditorExportPlatform, features: PackedStringArray) → bool`

[editor_export_plugin.cpp, строка 186](../source/editor/1a6025582dd06e.html#f29)

Модификаторы `virtual const`

Верните `true`, если этот плагин будет настраивать ресурсы на основе платформы и используемых функций.
При включении будут вызваны `_get_customization_configuration_hash` и `_customize_resource`, которые должны быть реализованы.

<a id="entry-5c0043e8faeed6"></a>

### `_begin_customize_scenes(platform: EditorExportPlatform, features: PackedStringArray) → bool`

[editor_export_plugin.cpp, строка 198](../source/editor/1a6025582dd06e.html#f31)

Модификаторы `virtual const`

Верните `true`, если этот плагин будет настраивать сцены на основе платформы и используемых функций.
При включении будут вызваны `_get_customization_configuration_hash` и `_customize_scene`, которые должны быть реализованы.
**Примечание:** `_customize_scene` будет вызван только для сцен, которые были изменены с момента последнего экспорта.

<a id="entry-af71355fbf2037"></a>

### `_customize_resource(resource: Resource, path: String) → Resource`

[editor_export_plugin.cpp, строка 192](../source/editor/1a6025582dd06e.html#f30)

Модификаторы `virtual required`

Настройте ресурс. Если в него внесены изменения, верните тот же или новый ресурс. В противном случае верните `null`. При возврате нового ресурса `resource` будет заменен копией нового ресурса.
Аргумент `path` используется только при настройке фактического файла, в противном случае это означает, что этот ресурс является частью другого и будет пустым.
Реализация этого метода требуется, если `_begin_customize_resources` возвращает `true`.
**Примечание:** При настройке любого из следующих типов и возврате другого ресурса другой ресурс не должен быть пропущен с помощью `skip` в `_export_file`:
- [AtlasTexture](type-AtlasTexture.md)
- [CompressedCubemap](type-CompressedCubemap.md)
- [CompressedCubemapArray](type-CompressedCubemapArray.md)
- [CompressedTexture2D](type-CompressedTexture2D.md)
- [CompressedTexture2DArray](type-CompressedTexture2DArray.md)
- [CompressedTexture3D](type-CompressedTexture3D.md)

<a id="entry-000dcc61dd64e1"></a>

### `_customize_scene(scene: Node, path: String) → Node`

[editor_export_plugin.cpp, строка 204](../source/editor/1a6025582dd06e.html#f32)

Модификаторы `virtual required`

Настройте сцену. Если в неё внесены изменения, верните ту же самую или новую сцену. В противном случае верните `null`. Если возвращается новая сцена, вы должны самостоятельно удалить старую.
Реализация этого метода необходима, если `_begin_customize_scenes` возвращает `true`.
**Примечание:** Чтобы изменить переменную в вашей сцене, используйте аннотацию `@export` при её объявлении.

<a id="entry-1f14ae015394c4"></a>

### `_end_customize_resources() → void`

[editor_export_plugin.cpp, строка 220](../source/editor/1a6025582dd06e.html#f35)

Модификаторы `virtual`

Это вызывается, когда завершается процесс настройки ресурсов.

<a id="entry-477979ea561c6b"></a>

### `_end_customize_scenes() → void`

[editor_export_plugin.cpp, строка 216](../source/editor/1a6025582dd06e.html#f34)

Модификаторы `virtual`

Это вызывается, когда заканчивается процесс настройки сцен.

<a id="entry-0f465675c32d47"></a>

### `_end_generate_apple_embedded_project(path: String, will_build_archive: bool) → void`

[editor_export_plugin.cpp, строка 334](../source/editor/1a6025582dd06e.html#f55)

Модификаторы `virtual`

Эта команда вызывается после генерации проекта Xcode, но до его сборки.
**Примечание:** Поддерживается только на iOS и visionOS.

<a id="entry-539e979752f51b"></a>

### `_export_begin(features: PackedStringArray, is_debug: bool, path: String, flags: int) → void`

[editor_export_plugin.cpp, строка 329](../source/editor/1a6025582dd06e.html#f53)

Модификаторы `virtual`

Виртуальный метод, который должен быть переопределен пользователем. Он вызывается при запуске экспорта и предоставляет всю информацию об экспорте. `features` — список функций для экспорта, `is_debug` — `true` для отладочных сборок, `path` — целевой путь для экспортированного проекта. `flags` используется только при запуске готового к запуску профиля, например, при использовании собственного запуска на Android.

<a id="entry-ab2011eb5cacdd"></a>

### `_export_end() → void`

[editor_export_plugin.cpp, строка 332](../source/editor/1a6025582dd06e.html#f54)

Модификаторы `virtual`

Виртуальный метод, который должен быть переопределен пользователем. Вызывается после завершения экспорта.

<a id="entry-93943c8f409130"></a>

### `_export_file(path: String, type: String, features: PackedStringArray) → void`

[editor_export_plugin.cpp, строка 326](../source/editor/1a6025582dd06e.html#f52)

Модификаторы `virtual`

Виртуальный метод, который должен быть переопределен пользователем. Вызывается для каждого экспортированного файла перед `_customize_resource` и `_customize_scene`. Аргументы могут использоваться для идентификации файла. `path` — это путь к файлу, `type` — это [Resource](type-Resource.md), представленный файлом (например, [PackedScene](type-PackedScene.md)), а `features` — это список функций для экспорта.
Вызов `skip` внутри этого обратного вызова сделает файл не включенным в экспорт.

<a id="entry-59105b24f16782"></a>

### `_get_android_dependencies(platform: EditorExportPlatform, debug: bool) → PackedStringArray`

Модификаторы `virtual const`

Виртуальный метод, который должен быть переопределен пользователем. Он вызывается для получения набора зависимостей Android, предоставляемых этим плагином. Каждая возвращаемая зависимость Android должна иметь формат удаленной двоичной зависимости Android: `org.godot.example:my-plugin:0.0.0`
Для получения дополнительной информации см. [документацию Android по зависимостям](https://developer.android.com/build/dependencies?agpversion=4.1#dependency-types).
**Примечание:** Поддерживается только на Android и требует включения `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-b115fac1eba9c0"></a>

### `_get_android_dependencies_maven_repos(platform: EditorExportPlatform, debug: bool) → PackedStringArray`

Модификаторы `virtual const`

Виртуальный метод, который должен быть переопределен пользователем. Он вызывается для получения URL-адресов репозиториев Maven для набора зависимостей Android, предоставляемых этим плагином.
Для получения дополнительной информации см. [документацию Gradle по управлению зависимостями](https://docs.gradle.org/current/userguide/dependency_management.html#sec:maven_repo).
**Примечание:** Репозиторий Maven от Google и репозиторий Maven Central уже включены по умолчанию.
**Примечание:** Поддерживается только на Android и требует включения `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-8025fe15da630e"></a>

### `_get_android_libraries(platform: EditorExportPlatform, debug: bool) → PackedStringArray`

Модификаторы `virtual const`

Виртуальный метод, который должен быть переопределен пользователем. Он вызывается для получения локальных путей к файлам архива библиотек Android (AAR), предоставляемым этим плагином.
**Примечание:** Относительные пути **должны** быть относительными к каталогу Godot `res://addons/`. Например, файл AAR, расположенный в `res://addons/hello_world_plugin/HelloWorld.release.aar`, может быть возвращен как абсолютный путь с помощью `res://addons/hello_world_plugin/HelloWorld.release.aar` или относительный путь с помощью `hello_world_plugin/HelloWorld.release.aar`.
**Примечание:** Поддерживается только на Android и требует включения `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-424a8a61a44cbe"></a>

### `_get_android_manifest_activity_element_contents(platform: EditorExportPlatform, debug: bool) → String`

Модификаторы `virtual const`

Виртуальный метод, который должен быть переопределен пользователем. Используется во время экспорта для обновления содержимого элемента `activity` в сгенерированном манифесте Android.
**Примечание:** Поддерживается только на Android и требует включения `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-32bc2356b82544"></a>

### `_get_android_manifest_application_element_contents(platform: EditorExportPlatform, debug: bool) → String`

Модификаторы `virtual const`

Виртуальный метод, который должен быть переопределен пользователем. Используется во время экспорта для обновления содержимого элемента `application` в сгенерированном манифесте Android.
**Примечание:** Поддерживается только на Android и требует включения `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-8e38d564cc2a8b"></a>

### `_get_android_manifest_element_contents(platform: EditorExportPlatform, debug: bool) → String`

Модификаторы `virtual const`

Виртуальный метод, который должен быть переопределен пользователем. Используется во время экспорта для обновления содержимого элемента `manifest` в сгенерированном манифесте Android.
**Примечание:** Поддерживается только на Android и требует включения `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-f8795115a2abab"></a>

### `_get_customization_configuration_hash() → int`

[editor_export_plugin.cpp, строка 210](../source/editor/1a6025582dd06e.html#f33)

Модификаторы `virtual required const`

Возвращает хеш на основе переданной конфигурации (как для сцен, так и для ресурсов). Это помогает поддерживать отдельные кэши для разных конфигураций экспорта.
Реализация этого метода необходима, если `_begin_customize_resources` возвращает `true`.
**Примечание:** `_customize_resource` и `_customize_scene` не будут вызываться при изменении скрипта [EditorExportPlugin](type-EditorExportPlugin.md), если этот хеш также не изменится.

<a id="entry-7b90ed0dc07abe"></a>

### `_get_export_features(platform: EditorExportPlatform, debug: bool) → PackedStringArray`

[editor_export_plugin.cpp, строка 282](../source/editor/1a6025582dd06e.html#f46)

Модификаторы `virtual const`

Возвращает [PackedStringArray](type-PackedStringArray.md) дополнительных функций, которые должен иметь этот пресет для заданной `platform`.

<a id="entry-de7915c5994312"></a>

### `_get_export_option_visibility(platform: EditorExportPlatform, option: String) → bool`

[editor_export_plugin.cpp, строка 308](../source/editor/1a6025582dd06e.html#f49)

Модификаторы `virtual const`

Проверяет `option` и возвращает видимость для указанной `platform`. Реализация по умолчанию возвращает `true` для всех опций.

<a id="entry-8a71dee4a56cf4"></a>

### `_get_export_option_warning(platform: EditorExportPlatform, option: String) → String`

[editor_export_plugin.cpp, строка 314](../source/editor/1a6025582dd06e.html#f50)

Модификаторы `virtual const`

Проверьте требования для заданного `option` и верните непустую строку предупреждения, если они не выполнены.
**Примечание:** Используйте `get_option` для проверки значения параметров экспорта.

<a id="entry-669f68cd144491"></a>

### `_get_export_options(platform: EditorExportPlatform) → Dictionary[]`

[editor_export_plugin.cpp, строка 288](../source/editor/1a6025582dd06e.html#f47)

Модификаторы `virtual const`

Верните список параметров экспорта, которые можно настроить для этого плагина экспорта.
Каждый элемент в возвращаемом значении — это [Dictionary](type-Dictionary.md) со следующими ключами:
- `option`: словарь со структурой, задокументированной `Object.get_property_list`, но все ключи являются необязательными.
- `default_value`: значение по умолчанию для этого параметра.
- `update_visibility`: необязательное логическое значение. Если установлено значение `true`, предустановка выдаст `Object.property_list_changed` при изменении параметра.

<a id="entry-c10bc4eeff501a"></a>

### `_get_export_options_overrides(platform: EditorExportPlatform) → Dictionary`

[editor_export_plugin.cpp, строка 320](../source/editor/1a6025582dd06e.html#f51)

Модификаторы `virtual const`

Возвращает [Dictionary](type-Dictionary.md) переопределенных значений для параметров экспорта, которые будут использоваться вместо значений, предоставленных пользователем. Переопределенные параметры будут скрыты из пользовательского интерфейса.


```
class MyExportPlugin extends EditorExportPlugin:
	func _get_name() -> String:
		return "MyExportPlugin"

	func _supports_platform(platform) -> bool:
		if platform is EditorExportPlatformPC:
			# Работает на всех настольных платформах, включая Windows, MacOS and Linux.
			return true
		return false

	func _get_export_options_overrides(platform) -> Dictionary:
		# Переопределите «Встроить PCK», чтобы он был всегда включен.
		return {
			"binary_format/embed_pck": true,
		}
```

<a id="entry-29fa2402099301"></a>

### `_get_name() → String`

Модификаторы `virtual required const`

Верните идентификатор имени этого плагина (для будущей идентификации экспортером). Плагины сортируются по имени перед экспортом.
Требуется реализация этого метода.

<a id="entry-1ea3d86449c60c"></a>

### `_should_update_export_options(platform: EditorExportPlatform) → bool`

[editor_export_plugin.cpp, строка 302](../source/editor/1a6025582dd06e.html#f48)

Модификаторы `virtual const`

Верните `true`, если результат `_get_export_options` изменился и параметры экспорта предустановки, соответствующей `platform`, должны быть обновлены.

<a id="entry-fb290747c8041e"></a>

### `_supports_platform(platform: EditorExportPlatform) → bool`

Модификаторы `virtual const`

Верните `true`, если плагин поддерживает указанную `platform`.

<a id="entry-fd7f963cbb5002"></a>

### `_update_android_prebuilt_manifest(platform: EditorExportPlatform, manifest_data: PackedByteArray) → PackedByteArray`

Модификаторы `virtual const`

Предоставьте доступ к предварительно созданному манифесту Android и позвольте плагину изменять его при необходимости.
Разработчики этого виртуального метода должны взять двоичные данные манифеста из `manifest_data`, скопировать их, изменить и затем вернуть с изменениями.
Если изменения не требуются, то следует вернуть пустой [PackedByteArray](type-PackedByteArray.md).

<a id="entry-810f770c8612b5"></a>

### `add_apple_embedded_platform_bundle_file(path: String) → void`

[editor_export_plugin.cpp, строка 114](../source/editor/1a6025582dd06e.html#f16)

Добавляет файл пакета встроенной платформы Apple из указанного `path` в экспортированный проект.

<a id="entry-de753b329e4013"></a>

### `add_apple_embedded_platform_cpp_code(code: String) → void`

[editor_export_plugin.cpp, строка 122](../source/editor/1a6025582dd06e.html#f18)

Добавляет код C++ к экспорту встроенной платформы Apple. Окончательный код создается из кода, добавленного каждым активным плагином экспорта.

<a id="entry-cffbe001bf0111"></a>

### `add_apple_embedded_platform_embedded_framework(path: String) → void`

[editor_export_plugin.cpp, строка 83](../source/editor/1a6025582dd06e.html#f9)

Добавляет динамическую библиотеку (*.dylib, *.framework) в фазу компоновки в проекте Xcode встроенной платформы Apple и встраивает ее в полученный двоичный файл.
**Примечание:** Для статических библиотек (*.a) это работает так же, как `add_apple_embedded_platform_framework`.
**Примечание:** Этот метод не следует использовать для системных библиотек, поскольку они уже присутствуют на устройстве.

<a id="entry-2afe635b31d464"></a>

### `add_apple_embedded_platform_framework(path: String) → void`

[editor_export_plugin.cpp, строка 79](../source/editor/1a6025582dd06e.html#f8)

Добавляет статическую библиотеку (*.a) или динамическую библиотеку (*.dylib, *.framework) на этапе компоновки в проект Xcode встраиваемой платформы Apple.

<a id="entry-bdcfaf05fee605"></a>

### `add_apple_embedded_platform_linker_flags(flags: String) → void`

[editor_export_plugin.cpp, строка 103](../source/editor/1a6025582dd06e.html#f14)

Добавляет флаги компоновщика для экспорта встроенной платформы Apple.

<a id="entry-43b4cbcf10a9c7"></a>

### `add_apple_embedded_platform_plist_content(plist_content: String) → void`

[editor_export_plugin.cpp, строка 95](../source/editor/1a6025582dd06e.html#f12)

Добавляет дополнительные поля в файл Info.plist проекта встроенной платформы Apple.

<a id="entry-f779b87bb92d58"></a>

### `add_apple_embedded_platform_project_static_lib(path: String) → void`

[editor_export_plugin.cpp, строка 138](../source/editor/1a6025582dd06e.html#f22)

Добавляет статическую библиотеку из указанного `path` в проект встроенной платформы Apple.

<a id="entry-ca27001f3e7b6d"></a>

### `add_file(path: String, file: PackedByteArray, remap: bool) → void`

[editor_export_plugin.cpp, строка 63](../source/editor/1a6025582dd06e.html#f5)

Добавляет пользовательский файл для экспорта. `path` — это виртуальный путь, который можно использовать для загрузки файла, `file` — это двоичные данные файла.
При вызове внутри `_export_file` и `remap` — это `true`, текущий файл не будет экспортирован, а вместо этого будет переназначен на этот пользовательский файл. `remap` игнорируется при вызове в других местах.
`file` не будет импортирован, поэтому рассмотрите возможность использования `_customize_resource` для переназначения импортированных ресурсов.

<a id="entry-3408b3baa6bd46"></a>

### `add_ios_bundle_file(path: String) → void`

Добавляет файл пакета iOS из указанного `path` в экспортированный проект.

**deprecated** Вместо этого используйте `add_apple_embedded_platform_bundle_file`.

<a id="entry-33ef1c3ce64c53"></a>

### `add_ios_cpp_code(code: String) → void`

Добавляет код C++ в экспорт iOS. Окончательный код создается из кода, добавленного каждым активным плагином экспорта.

**deprecated** Вместо этого используйте `add_apple_embedded_platform_cpp_code`.

<a id="entry-48a0eab532a0f9"></a>

### `add_ios_embedded_framework(path: String) → void`

Добавляет динамическую библиотеку (*.dylib, *.framework) в фазу компоновки в проекте iOS Xcode и встраивает ее в результирующий двоичный файл.
**Примечание:** Для статических библиотек (*.a) это работает так же, как `add_apple_embedded_platform_framework`.
**Примечание:** Этот метод не следует использовать для системных библиотек, поскольку они уже присутствуют на устройстве.

**deprecated** Вместо этого используйте `add_apple_embedded_platform_embedded_framework`.

<a id="entry-e5ced5dc73acf2"></a>

### `add_ios_framework(path: String) → void`

Добавляет статическую библиотеку (*.a) или динамическую библиотеку (*.dylib, *.framework) на этапе компоновки в проект iOS Xcode.

**deprecated** Вместо этого используйте `add_apple_embedded_platform_framework`.

<a id="entry-d116da2e3a3243"></a>

### `add_ios_linker_flags(flags: String) → void`

Добавляет флаги компоновщика для экспорта iOS.

**deprecated** Вместо этого используйте `add_apple_embedded_platform_linker_flags`.

<a id="entry-99d5facb36efbe"></a>

### `add_ios_plist_content(plist_content: String) → void`

Добавляет дополнительные поля в файл Info.plist проекта iOS.

**deprecated** Вместо этого используйте `add_apple_embedded_platform_plist_content`.

<a id="entry-abe0f62508e6c2"></a>

### `add_ios_project_static_lib(path: String) → void`

Добавляет статическую библиотеку из указанного `path` в проект iOS.

**deprecated** Вместо этого используйте `add_apple_embedded_platform_project_static_lib`.

<a id="entry-041567e162ba6e"></a>

### `add_macos_plugin_file(path: String) → void`

[editor_export_plugin.cpp, строка 130](../source/editor/1a6025582dd06e.html#f20)

Добавляет файл или каталог, соответствующий `path`, в каталог `PlugIns` пакета приложений macOS.
**Примечание:** Это полезно только для экспорта macOS.

<a id="entry-7160d601a9bc38"></a>

### `add_shared_object(path: String, tags: PackedStringArray, target: String) → void`

[editor_export_plugin.cpp, строка 71](../source/editor/1a6025582dd06e.html#f6)

Добавляет общий объект или каталог, содержащий только общие объекты с заданными `tags` и назначением `path`.
**Примечание:** В случае экспорта macOS эти общие объекты будут добавлены в каталог `Frameworks` пакета приложения.
В случае кода каталога возникнет ошибка, если вы поместите некодовый объект в каталог.

<a id="entry-108fa5589c43bc"></a>

### `get_export_platform() → EditorExportPlatform`

[editor_export_plugin.cpp, строка 55](../source/editor/1a6025582dd06e.html#f4)

Модификаторы `const`

Возвращает используемую в данный момент экспортную платформу.

<a id="entry-74bd4fa91d5a75"></a>

### `get_export_preset() → EditorExportPreset`

[editor_export_plugin.cpp, строка 51](../source/editor/1a6025582dd06e.html#f3)

Модификаторы `const`

Возвращает текущий используемый пресет экспорта.

<a id="entry-2703951b75a8ae"></a>

### `get_option(name: StringName) → Variant`

[editor_export_plugin.cpp, строка 146](../source/editor/1a6025582dd06e.html#f24)

Модификаторы `const`

Возвращает текущее значение параметра экспорта, предоставленного `_get_export_options`.

<a id="entry-a50115b2d1b0f9"></a>

### `skip() → void`

[editor_export_plugin.cpp, строка 344](../source/editor/1a6025582dd06e.html#f57)

Вызывается внутри `_export_file`. Пропускает текущий файл, поэтому он не включается в экспорт.

## Реализация в исходниках

- [editor/export/editor_export_plugin.cpp](../source/editor/1a6025582dd06e.html)
- [editor/export/editor_export_plugin.h](../source/editor/ec4f2d625ebb9c.html)
