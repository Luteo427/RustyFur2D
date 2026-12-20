# OpenXRInteractionProfileMetadata

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRInteractionProfileMetadata.xml)

Метакласс, регистрирующий поддерживаемые устройства в OpenXR.

Этот класс позволяет ядру и расширениям OpenXR регистрировать метаданные, относящиеся к поддерживаемым устройствам взаимодействия, таким как контроллеры, трекеры, тактильные устройства и т. д. Он в основном используется редактором карты действий и для очистки любой карты действий путем удаления записей, зависящих от расширения, когда это применимо.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-13dfd14b2ca1a2"></a>

### `register_interaction_profile(display_name: String, openxr_path: String, openxr_extension_names: String) → void`

[openxr_interaction_profile_metadata.cpp, строка 98](../source/modules/49ba2089bf6554.html#f8)

Регистрирует профиль взаимодействия, используя его обозначение OpenXR (например, `/interaction_profiles/khr/simple_controller` — это профиль для простого контроллера OpenXR).
`display_name` — это описание, отображаемое пользователю. `openxr_path` — это путь к регистрируемому профилю взаимодействия. `openxr_extension_names` при необходимости ограничивает этот профиль только включенным/доступным расширением. Если расширение недоступно, профиль и все связанные с ним записи, используемые в карте действий, отфильтровываются.

<a id="entry-999213be90fbd1"></a>

### `register_io_path(interaction_profile: String, display_name: String, toplevel_path: String, openxr_path: String, openxr_extension_names: String, action_type: int) → void`

[openxr_interaction_profile_metadata.cpp, строка 109](../source/modules/49ba2089bf6554.html#f9)

Аргумент `action_type` · Перечисление `OpenXRAction.ActionType`

Регистрирует путь ввода/вывода для заданного `interaction_profile`. Профиль должен быть предварительно зарегистрирован с помощью `register_interaction_profile`. `display_name` — это описание, отображаемое пользователю. `toplevel_path` указывает путь привязки, к которому может быть привязан этот ввод/вывод (например, `/user/hand/left` или `/user/hand/right`). `openxr_path` — это регистрируемый ввод/вывод действия (например, `/user/hand/left/input/aim/pose`). `openxr_extension_names` ограничивает этот ввод/вывод включенным/доступным расширением; при этом не обязательно повторять расширение в профиле, но следует учитывать перекрывающиеся расширения (например, `XR_EXT_palm_pose`, которое вводит пути ввода `…/input/palm_ext/pose`). `action_type` определяет тип ввода или вывода, предоставляемый OpenXR.

<a id="entry-f9dc6da6a33227"></a>

### `register_path_rename(old_name: String, new_name: String) → void`

[openxr_interaction_profile_metadata.cpp, строка 72](../source/modules/49ba2089bf6554.html#f5)

Позволяет переименовывать старые пути ввода/вывода в новые пути для загрузки и обработки старых карт действий.

<a id="entry-242e8ca2958721"></a>

### `register_profile_rename(old_name: String, new_name: String) → void`

[openxr_interaction_profile_metadata.cpp, строка 58](../source/modules/49ba2089bf6554.html#f3)

Позволяет переименовывать старые пути к профилям взаимодействия в новые пути для загрузки и обработки старых карт действий.

<a id="entry-f3481bfdc9f990"></a>

### `register_top_level_path(display_name: String, openxr_path: String, openxr_extension_names: String) → void`

[openxr_interaction_profile_metadata.cpp, строка 86](../source/modules/49ba2089bf6554.html#f7)

Регистрирует путь верхнего уровня, к которому могут быть привязаны профили. Например, `/user/hand/left` обозначает точку привязки для левой руки игрока. Расширения могут регистрировать дополнительные пути верхнего уровня, например, расширение тактильного жилета может зарегистрировать `/user/body/vest`.
`display_name` — это имя, отображаемое пользователю. `openxr_path` — это регистрируемый путь верхнего уровня. `openxr_extension_names` является необязательным и гарантирует, что путь верхнего уровня будет использоваться только в том случае, если указанное расширение доступно/включено.
Когда путь верхнего уровня будет привязан OpenXR, создается экземпляр [XRPositionalTracker](type-XRPositionalTracker.md) для управления состоянием устройства.

## Реализация в исходниках

- [modules/openxr/action_map/openxr_interaction_profile_metadata.cpp](../source/modules/49ba2089bf6554.html)
- [modules/openxr/action_map/openxr_interaction_profile_metadata.h](../source/modules/d40d8903f594b4.html)
