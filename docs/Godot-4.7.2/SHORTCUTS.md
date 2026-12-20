# Команды редактора

Идентификаторы действий, русские подписи при наличии перевода и код регистрации сочетаний. CMD_OR_CTRL выбирает системный модификатор. Действие может иметь несколько регистраций, переопределение для платформы и пользовательскую настройку. Пункты меню без зарегистрированного сочетания также описаны в руководстве редактора.

## `animation_bezier_editor/deselect_all_keys` — Снять выделение с ключей

```cpp
ED_SHORTCUT("animation_bezier_editor/deselect_all_keys", TTRC("Deselect All Keys"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::A);
```

[editor/animation/animation_bezier_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_bezier_editor.cpp#L2740)

## `animation_bezier_editor/focus` — Фокус

```cpp
ED_SHORTCUT("animation_bezier_editor/focus", TTRC("Focus"), Key::F);
```

[editor/animation/animation_bezier_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_bezier_editor.cpp#L2738)

## `animation_bezier_editor/select_all_keys` — Выделить все ключи

```cpp
ED_SHORTCUT("animation_bezier_editor/select_all_keys", TTRC("Select All Keys"), KeyModifierMask::CMD_OR_CTRL | Key::A);
```

[editor/animation/animation_bezier_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_bezier_editor.cpp#L2739)

## `animation_editor/add_reset_value` — Добавить треки в RESET

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/add_reset_value", TTRC("Add tracks to RESET")), EDIT_ADD_RESET_KEY);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8456)

## `animation_editor/apply_reset` — Применить RESET

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/apply_reset", TTRC("Apply RESET")), EDIT_APPLY_RESET);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8457)

## `animation_editor/auto_fit` — Уместить в панель

```cpp
ED_SHORTCUT("animation_editor/auto_fit", TTRC("Fit to panel"), KeyModifierMask::ALT | Key::F);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8402)

## `animation_editor/copy_selected_keys` — Копировать выделенные ключи

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/copy_selected_keys", TTRC("Copy Selected Keys"), KeyModifierMask::CMD_OR_CTRL | Key::C), EDIT_COPY_KEYS);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8439)

## `animation_editor/cut_selected_keys` — Вырезать выделенные ключи

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/cut_selected_keys", TTRC("Cut Selected Keys"), KeyModifierMask::CMD_OR_CTRL | Key::X), EDIT_CUT_KEYS);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8438)

## `animation_editor/delete_selection` — Удалить выделенное

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/delete_selection", TTRC("Delete Selection"), Key::KEY_DELETE), EDIT_DELETE_SELECTION);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8446)

## `animation_editor/duplicate_selected_keys` — Дублировать выделенные ключи

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/duplicate_selected_keys", TTRC("Duplicate Selected Keys"), KeyModifierMask::CMD_OR_CTRL | Key::D), EDIT_DUPLICATE_SELECTED_KEYS);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8437)

## `animation_editor/go_to_next_keyframe` — Перейти к следующему ключевому кадру

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/go_to_next_keyframe", TTRC("Go to Next Keyframe"), KeyModifierMask::SHIFT | KeyModifierMask::ALT | Key::D), EDIT_GOTO_NEXT_KEYFRAME);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8452)

## `animation_editor/go_to_previous_keyframe` — Перейти к предыдущему ключевому кадру

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/go_to_previous_keyframe", TTRC("Go to Previous Keyframe"), KeyModifierMask::SHIFT | KeyModifierMask::ALT | Key::A), EDIT_GOTO_PREV_KEYFRAME);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8453)

## `animation_editor/goto_next_step` — Перейти к следующему шагу

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/goto_next_step", TTRC("Go to Next Step"), KeyModifierMask::CMD_OR_CTRL | Key::RIGHT), EDIT_GOTO_NEXT_STEP);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8449)

## `animation_editor/goto_prev_step` — Перейти к предыдущему шагу

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/goto_prev_step", TTRC("Go to Previous Step"), KeyModifierMask::CMD_OR_CTRL | Key::LEFT), EDIT_GOTO_PREV_STEP);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8450)

## `animation_editor/move_first_selected_key_to_cursor` — Переместить первый выбранный ключ к курсору

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/move_first_selected_key_to_cursor", TTRC("Move First Selected Key to Cursor"), Key::BRACKETLEFT), EDIT_MOVE_FIRST_SELECTED_KEY_TO_CURSOR);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8443)

## `animation_editor/move_last_selected_key_to_cursor` — Переместить последний выбранный ключ к курсору

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/move_last_selected_key_to_cursor", TTRC("Move Last Selected Key to Cursor"), Key::BRACKETRIGHT), EDIT_MOVE_LAST_SELECTED_KEY_TO_CURSOR);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8444)

## `animation_editor/paste_keys` — Вставить ключи

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/paste_keys", TTRC("Paste Keys"), KeyModifierMask::CMD_OR_CTRL | Key::V), EDIT_PASTE_KEYS);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8440)

## `animation_editor/play_animation` — Воспроизвести анимацию

```cpp
ED_SHORTCUT("animation_editor/play_animation", TTRC("Play Animation"), Key::D, true);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2337)

## `animation_editor/play_animation_backwards` — Воспроизвести анимацию в обратном направлении

```cpp
ED_SHORTCUT("animation_editor/play_animation_backwards", TTRC("Play Animation Backwards"), Key::A, true);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2338)

## `animation_editor/play_animation_from_end` — Воспроизвести анимацию в обратном направлении с конца

```cpp
ED_SHORTCUT("animation_editor/play_animation_from_end", TTRC("Play Animation Backwards from End"), KeyModifierMask::SHIFT + Key::A, true);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2340)

## `animation_editor/play_animation_from_start` — Воспроизвести выбранную анимацию с начала

```cpp
ED_SHORTCUT("animation_editor/play_animation_from_start", TTRC("Play Animation from Start"), KeyModifierMask::SHIFT + Key::D, true);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2339)

## `animation_editor/set_end_offset` — Установка сдвига от конца (аудио)

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/set_end_offset", TTRC("Set End Offset (Audio)"), KeyModifierMask::CMD_OR_CTRL | Key::BRACKETRIGHT), EDIT_SET_END_OFFSET);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8433)

## `animation_editor/set_start_offset` — Установка сдвига от начала (аудио)

```cpp
edit->get_popup()->add_shortcut(ED_SHORTCUT("animation_editor/set_start_offset", TTRC("Set Start Offset (Audio)"), KeyModifierMask::CMD_OR_CTRL | Key::BRACKETLEFT), EDIT_SET_START_OFFSET);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8432)

## `animation_editor/stop_animation` — Пауза/Остановка анимации

```cpp
ED_SHORTCUT("animation_editor/stop_animation", TTRC("Pause/Stop Animation"), Key::S, true);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2336)

## `animation_editor/toggle_function_names` — Переключение имён методов

```cpp
function_name_toggler->set_shortcut(ED_SHORTCUT("animation_editor/toggle_function_names", TTRC("Toggle method names")));
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L8291)

## `animation_marker_edit/delete_selection` — Удалить Маркер(ы)

```cpp
menu->add_shortcut(ED_SHORTCUT("animation_marker_edit/delete_selection", TTRC("Delete Marker(s)"), Key::KEY_DELETE), MENU_KEY_DELETE);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L9754)

## `animation_marker_edit/rename_marker` — Переименовать маркер

```cpp
menu->add_shortcut(ED_SHORTCUT("animation_marker_edit/rename_marker", TTRC("Rename Marker"), Key::R), MENU_KEY_RENAME);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L9753)

## `animation_marker_edit/toggle_marker_names` — Показать все имена маркеров

```cpp
menu->add_shortcut(ED_SHORTCUT("animation_marker_edit/toggle_marker_names", TTRC("Show All Marker Names"), Key::M), MENU_KEY_TOGGLE_MARKER_NAMES);
```

[editor/animation/animation_track_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_track_editor.cpp#L9755)

## `animation_player_editor/animation_libraries` — Управление анимациями…

```cpp
tool_anim->get_popup()->add_shortcut(ED_SHORTCUT("animation_player_editor/animation_libraries", TTRC("Manage Animations...")), TOOL_ANIM_LIBRARY);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2142)

## `animation_player_editor/duplicate_animation` — Дублировать…

```cpp
tool_anim->get_popup()->add_shortcut(ED_SHORTCUT("animation_player_editor/duplicate_animation", TTRC("Duplicate...")), TOOL_DUPLICATE_ANIM);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2144)

## `animation_player_editor/edit_transitions` — Редактировать переходы…

```cpp
tool_anim->get_popup()->add_shortcut(ED_SHORTCUT("animation_player_editor/edit_transitions", TTRC("Edit Transitions...")), TOOL_EDIT_TRANSITIONS);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2147)

## `animation_player_editor/new_animation` — Новый…

```cpp
tool_anim->get_popup()->add_shortcut(ED_SHORTCUT("animation_player_editor/new_animation", TTRC("New...")), TOOL_NEW_ANIM);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2140)

## `animation_player_editor/open_animation_in_inspector` — Открыть в инспекторе

```cpp
tool_anim->get_popup()->add_shortcut(ED_SHORTCUT("animation_player_editor/open_animation_in_inspector", TTRC("Open in Inspector")), TOOL_EDIT_RESOURCE);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2148)

## `animation_player_editor/remove_animation` — Удалить

```cpp
tool_anim->get_popup()->add_shortcut(ED_SHORTCUT("animation_player_editor/remove_animation", TTRC("Remove")), TOOL_REMOVE_ANIM);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2150)

## `animation_player_editor/rename_animation` — Переименовать…

```cpp
tool_anim->get_popup()->add_shortcut(ED_SHORTCUT("animation_player_editor/rename_animation", TTRC("Rename...")), TOOL_RENAME_ANIM);
```

[editor/animation/animation_player_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/animation/animation_player_editor_plugin.cpp#L2146)

## `audio_bus_editor/delete_selected_bus` — Удалить шину

```cpp
bus_popup->add_shortcut(ED_SHORTCUT("audio_bus_editor/delete_selected_bus", TTRC("Delete Bus"), Key::KEY_DELETE));
```

[editor/audio/editor_audio_buses.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/audio/editor_audio_buses.cpp#L1177)

## `audio_bus_editor/duplicate_selected_bus` — Дублировать шину

```cpp
bus_popup->add_shortcut(ED_SHORTCUT("audio_bus_editor/duplicate_selected_bus", TTRC("Duplicate Bus"), KeyModifierMask::CMD_OR_CTRL | Key::D));
```

[editor/audio/editor_audio_buses.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/audio/editor_audio_buses.cpp#L1176)

## `audio_stream_editor/audio_preview_play_pause` — Воспроизвести/приостановить звуковое превью

```cpp
_play_button->set_shortcut(ED_SHORTCUT("audio_stream_editor/audio_preview_play_pause", TTRC("Audio Preview Play/Pause"), Key::SPACE));
```

[editor/audio/audio_stream_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/audio/audio_stream_editor_plugin.cpp#L249)

## `canvas_item_editor/anim_auto_insert_key` — Автовставка ключа

```cpp
key_auto_insert_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/anim_auto_insert_key", TTRC("Auto Insert Key")));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6075)

## `canvas_item_editor/anim_clear_pose` — Очистить позу

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/anim_clear_pose", TTRC("Clear Pose"), KeyModifierMask::SHIFT | Key::K), ANIM_CLEAR_POSE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6096)

## `canvas_item_editor/anim_copy_pose` — Копировать позу

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/anim_copy_pose", TTRC("Copy Pose")), ANIM_COPY_POSE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6094)

## `canvas_item_editor/anim_insert_key` — Вставить ключ

```cpp
key_insert_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/anim_insert_key", TTRC("Insert Key"), Key::INSERT));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6066)

## `canvas_item_editor/anim_insert_key_existing_tracks` — Вставить ключ (существующие дорожки)

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/anim_insert_key_existing_tracks", TTRC("Insert Key (Existing Tracks)"), KeyModifierMask::CMD_OR_CTRL + Key::INSERT), ANIM_INSERT_KEY_EXISTING);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6092)

## `canvas_item_editor/anim_paste_pose` — Вставить позу

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/anim_paste_pose", TTRC("Paste Pose")), ANIM_PASTE_POSE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6095)

## `canvas_item_editor/auto_resample_canvas_items` — Автоматическое изменение размера элементов холста

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/auto_resample_canvas_items", TTRC("Auto Resample CanvasItems")), AUTO_RESAMPLE_CANVAS_ITEMS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6004)

## `canvas_item_editor/cancel_transform` — Отменить трансформацию

```cpp
ED_SHORTCUT("canvas_item_editor/cancel_transform", TTRC("Cancel Transformation"), Key::ESCAPE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5673)

## `canvas_item_editor/center_selection` — Центрировать выбранное

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/center_selection", TTRC("Center Selection"), Key::F), VIEW_CENTER_TO_SELECTION);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5998)

## `canvas_item_editor/clear_guides` — Очистить направляющие

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/clear_guides", TTRC("Clear Guides")), CLEAR_GUIDES);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6000)

## `canvas_item_editor/configure_snap` — Настроить привязку…

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/configure_snap", TTRC("Configure Snap...")), SNAP_CONFIGURE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5895)

## `canvas_item_editor/divide_grid_step` — Разделить шаг сетки на 2

```cpp
divide_grid_step_shortcut = ED_SHORTCUT("canvas_item_editor/divide_grid_step", TTRC("Divide grid step by 2"), Key::KP_DIVIDE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6122)

## `canvas_item_editor/frame_selection` — Кадрировать выбранное

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/frame_selection", TTRC("Frame Selection"), KeyModifierMask::SHIFT | Key::F), VIEW_FRAME_TO_SELECTION);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5999)

## `canvas_item_editor/move_mode` — Режим перемещения

```cpp
move_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/move_mode", TTRC("Move Mode"), Key::W, true));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5781)

## `canvas_item_editor/multiply_grid_step` — Умножить шаг сетки на 2

```cpp
multiply_grid_step_shortcut = ED_SHORTCUT("canvas_item_editor/multiply_grid_step", TTRC("Multiply grid step by 2"), Key::KP_MULTIPLY);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6121)

## `canvas_item_editor/pan_mode` — Режим панорамирования

```cpp
pan_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/pan_mode", TTRC("Pan Mode"), Key::G));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5825)

## `canvas_item_editor/pan_view` — Панорамировать вид

```cpp
ED_SHORTCUT("canvas_item_editor/pan_view", TTRC("Pan View"), Key::SPACE);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8645)

## `canvas_item_editor/preview_canvas_scale` — Предпросмотр масштаба холста

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/preview_canvas_scale", TTRC("Preview Canvas Scale")), PREVIEW_CANVAS_SCALE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6006)

## `canvas_item_editor/reset_transform_position` — Сбросить позицию

```cpp
reset_transform_position_shortcut = ED_SHORTCUT("canvas_item_editor/reset_transform_position", TTRC("Reset Position"), KeyModifierMask::ALT + Key::W);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6123)

## `canvas_item_editor/reset_transform_rotation` — Сбросить вращение

```cpp
reset_transform_rotation_shortcut = ED_SHORTCUT("canvas_item_editor/reset_transform_rotation", TTRC("Reset Rotation"), KeyModifierMask::ALT + Key::E);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6124)

## `canvas_item_editor/reset_transform_scale` — Сбросить масштаб

```cpp
reset_transform_scale_shortcut = ED_SHORTCUT("canvas_item_editor/reset_transform_scale", TTRC("Reset Scale"), KeyModifierMask::ALT + Key::R);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L6125)

## `canvas_item_editor/resize_region_rect` — Перетащить для изменения размера прям. области

```cpp
resize_region_rect->set_shortcut(ED_SHORTCUT("canvas_item_editor/resize_region_rect", TTRC("Drag to Resize Region Rect"), KeyModifierMask::CMD_OR_CTRL | Key::R));
```

[editor/scene/2d/sprite_2d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/sprite_2d_editor_plugin.cpp#L647)

## `canvas_item_editor/rotate_mode` — Режим вращения

```cpp
rotate_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/rotate_mode", TTRC("Rotate Mode"), Key::E, true));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5790)

## `canvas_item_editor/ruler_mode` — Режим измерения

```cpp
ruler_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/ruler_mode", TTRC("Ruler Mode"), Key::M));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5834)

## `canvas_item_editor/scale_mode` — Режим масштабирования

```cpp
scale_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/scale_mode", TTRC("Scale Mode"), Key::R, true));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5799)

## `canvas_item_editor/scene_paint_mode` — Режим рисования сцены

```cpp
scene_paint_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/scene_paint_mode", TTRC("Scene Paint Mode"), Key::B, true));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5770)

## `canvas_item_editor/select_mode` — Режим выделения

```cpp
select_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/select_mode", TTRC("Select Mode"), Key::Q, true));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5761)

## `canvas_item_editor/show_group_gizmos` — Группа

```cpp
gizmos_menu->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_group_gizmos", TTRC("Group")), SHOW_GROUP_GIZMOS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5992)

## `canvas_item_editor/show_guides` — Показывать направляющие

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_guides", TTRC("Show Guides"), Key::Y), SHOW_GUIDES);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5981)

## `canvas_item_editor/show_helpers` — Показывать помощников

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_helpers", TTRC("Show Helpers"), KeyModifierMask::SHIFT | Key::H), SHOW_HELPERS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5979)

## `canvas_item_editor/show_lock_gizmos` — Заблокировать

```cpp
gizmos_menu->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_lock_gizmos", TTRC("Lock")), SHOW_LOCK_GIZMOS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5991)

## `canvas_item_editor/show_origin` — Показывать центр

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_origin", TTRC("Show Origin")), SHOW_ORIGIN);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5982)

## `canvas_item_editor/show_position_gizmos` — Позиция

```cpp
gizmos_menu->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_position_gizmos", TTRC("Position")), SHOW_POSITION_GIZMOS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5990)

## `canvas_item_editor/show_rulers` — Показывать линейки

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_rulers", TTRC("Show Rulers")), SHOW_RULERS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5980)

## `canvas_item_editor/show_transformation_gizmos` — Трансформация

```cpp
gizmos_menu->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_transformation_gizmos", TTRC("Transformation")), SHOW_TRANSFORMATION_GIZMOS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5993)

## `canvas_item_editor/show_viewport` — Показывать окно просмотра

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/show_viewport", TTRC("Show Viewport")), SHOW_VIEWPORT);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5983)

## `canvas_item_editor/skeleton_make_bones` — Создать узлы Bone2D из узлов

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/skeleton_make_bones", TTRC("Make Bone2D Node(s) from Node(s)"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::B), SKELETON_MAKE_BONES);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5950)

## `canvas_item_editor/skeleton_show_bones` — Показать кости

```cpp
p->add_shortcut(ED_SHORTCUT("canvas_item_editor/skeleton_show_bones", TTRC("Show Bones")), SKELETON_SHOW_BONES);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5948)

## `canvas_item_editor/snap_guides` — Привязка к направляющим

```cpp
smartsnap_config_popup->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/snap_guides", TTRC("Snap to Guides")), SNAP_USE_GUIDES);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5891)

## `canvas_item_editor/snap_node_anchors` — Привязка к якорю узла

```cpp
smartsnap_config_popup->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/snap_node_anchors", TTRC("Snap to Node Anchor")), SNAP_USE_NODE_ANCHORS);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5887)

## `canvas_item_editor/snap_node_center` — Привязка к центру узла

```cpp
smartsnap_config_popup->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/snap_node_center", TTRC("Snap to Node Center")), SNAP_USE_NODE_CENTER);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5889)

## `canvas_item_editor/snap_node_parent` — Привязка к родителю

```cpp
smartsnap_config_popup->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/snap_node_parent", TTRC("Snap to Parent")), SNAP_USE_NODE_PARENT);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5886)

## `canvas_item_editor/snap_node_sides` — Привязка к сторонам узла

```cpp
smartsnap_config_popup->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/snap_node_sides", TTRC("Snap to Node Sides")), SNAP_USE_NODE_SIDES);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5888)

## `canvas_item_editor/snap_other_nodes` — Привязка к другим узлам

```cpp
smartsnap_config_popup->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/snap_other_nodes", TTRC("Snap to Other Nodes")), SNAP_USE_OTHER_NODES);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5890)

## `canvas_item_editor/snap_relative` — Относительная привязка

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/snap_relative", TTRC("Snap Relative")), SNAP_RELATIVE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5880)

## `canvas_item_editor/toggle_grid` — Переключить сетку

```cpp
grid_menu->add_shortcut(ED_SHORTCUT("canvas_item_editor/toggle_grid", TTRC("Toggle Grid"), KeyModifierMask::CMD_OR_CTRL | Key::APOSTROPHE));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5976)

## `canvas_item_editor/use_grid_snap` — Использовать привязку к сетке

```cpp
grid_snap_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/use_grid_snap", TTRC("Use Grid Snap"), KeyModifierMask::SHIFT | Key::G));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5863)

## `canvas_item_editor/use_local_space` — Использовать локальное пространство

```cpp
local_space_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/use_local_space", TTRC("Use Local Space"), Key::T));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5846)

## `canvas_item_editor/use_pixel_snap` — Использовать попиксельную привязку

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/use_pixel_snap", TTRC("Use Pixel Snap")), SNAP_USE_PIXEL);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5881)

## `canvas_item_editor/use_rotation_snap` — Использовать привязку вращения

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/use_rotation_snap", TTRC("Use Rotation Snap")), SNAP_USE_ROTATION);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5878)

## `canvas_item_editor/use_scale_snap` — Использовать привязку масштабирования

```cpp
p->add_check_shortcut(ED_SHORTCUT("canvas_item_editor/use_scale_snap", TTRC("Use Scale Snap")), SNAP_USE_SCALE);
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5879)

## `canvas_item_editor/use_smart_snap` — Использовать умную привязку

```cpp
smart_snap_button->set_shortcut(ED_SHORTCUT("canvas_item_editor/use_smart_snap", TTRC("Use Smart Snap"), KeyModifierMask::SHIFT | Key::S));
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5855)

## `canvas_item_editor/zoom_100_percent` — Масштаб 100%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_100_percent", TTRC("Zoom to 100%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5692)

## `canvas_item_editor/zoom_12.5_percent` — Масштаб 12,5%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_12.5_percent", TTRC("Zoom to 12.5%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5683)

## `canvas_item_editor/zoom_1600_percent` — Масштаб 1600%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_1600_percent", TTRC("Zoom to 1600%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5704)

## `canvas_item_editor/zoom_200_percent` — Масштаб 200%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_200_percent", TTRC("Zoom to 200%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5695)

## `canvas_item_editor/zoom_25_percent` — Масштаб 25%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_25_percent", TTRC("Zoom to 25%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5686)

## `canvas_item_editor/zoom_3.125_percent` — Масштаб 3,125%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_3.125_percent", TTRC("Zoom to 3.125%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5677)

## `canvas_item_editor/zoom_400_percent` — Масштаб 400%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_400_percent", TTRC("Zoom to 400%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5698)

## `canvas_item_editor/zoom_50_percent` — Масштаб 50%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_50_percent", TTRC("Zoom to 50%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5689)

## `canvas_item_editor/zoom_6.25_percent` — Масштаб 6,25%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_6.25_percent", TTRC("Zoom to 6.25%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5680)

## `canvas_item_editor/zoom_800_percent` — Масштаб 800%

```cpp
ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_800_percent", TTRC("Zoom to 800%"),
```

[editor/scene/canvas_item_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/canvas_item_editor_plugin.cpp#L5701)

## `canvas_item_editor/zoom_minus` — Отдалить

```cpp
zoom_minus->set_shortcut(ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_minus", TTRC("Zoom Out"), { int32_t(KeyModifierMask::CMD_OR_CTRL | Key::MINUS), int32_t(KeyModifierMask::CMD_OR_CTRL | Key::KP_SUBTRACT) }));
```

[editor/gui/editor_zoom_widget.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/gui/editor_zoom_widget.cpp#L197)

## `canvas_item_editor/zoom_plus` — Приблизить

```cpp
zoom_plus->set_shortcut(ED_SHORTCUT_ARRAY("canvas_item_editor/zoom_plus", TTRC("Zoom In"), { int32_t(KeyModifierMask::CMD_OR_CTRL | Key::EQUAL), int32_t(KeyModifierMask::CMD_OR_CTRL | Key::KP_ADD) }));
```

[editor/gui/editor_zoom_widget.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/gui/editor_zoom_widget.cpp#L228)

## `connections_editor/disconnect` — Отсоединить

```cpp
slot_menu->add_shortcut(ED_SHORTCUT("connections_editor/disconnect", TTRC("Disconnect"), Key::KEY_DELETE), SLOT_MENU_DISCONNECT);
```

[editor/scene/connections_dialog.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/connections_dialog.cpp#L1821)

## `debugger/break` — Пауза

```cpp
ED_SHORTCUT("debugger/break", TTRC("Break"));
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L51)

## `debugger/continue` — Продолжить

```cpp
ED_SHORTCUT("debugger/continue", TTRC("Continue"), Key::F12);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L52)

## `debugger/debug_with_external_editor` — Отладка с помощью внешнего редактора

```cpp
ED_SHORTCUT("debugger/debug_with_external_editor", TTRC("Debug with External Editor"));
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L53)

## `debugger/step_into` — Шаг с заходом

```cpp
ED_SHORTCUT("debugger/step_into", TTRC("Step Into"), Key::F11);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L48)

## `debugger/step_out` — Шаг из

```cpp
ED_SHORTCUT("debugger/step_out", TTRC("Step Out"), KeyModifierMask::ALT | Key::F11);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L50)

## `debugger/step_over` — Шаг с обходом

```cpp
ED_SHORTCUT("debugger/step_over", TTRC("Step Over"), Key::F10);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L49)

## `editor/clear_output` — Очистить вывод

```cpp
clear_button->set_shortcut(ED_SHORTCUT("editor/clear_output", TTRC("Clear Output"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::K));
```

[editor/editor_log.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_log.cpp#L537)

## `editor/clear_recent` — Очистить недавние сцены

```cpp
recent_scenes->add_shortcut(ED_SHORTCUT("editor/clear_recent", TTRC("Clear Recent Scenes")));
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L5489)

## `editor/close_scene`

```cpp
ED_SHORTCUT_OVERRIDE("editor/close_scene", "macos", KeyModifierMask::CMD_OR_CTRL + Key::W);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8957)

## `editor/command_palette` — Палитра команд…

```cpp
ED_SHORTCUT("editor/command_palette", TTRC("Command Palette..."), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::P);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8977)

## `editor/deploy_with_remote_debug` — Развёртывание с удалённой отладкой

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/deploy_with_remote_debug", TTRC("Deploy with Remote Debug")), RUN_DEPLOY_REMOTE_DEBUG);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L64)

## `editor/distraction_free_mode`

```cpp
ED_SHORTCUT_OVERRIDE("editor/distraction_free_mode", "macos", KeyModifierMask::META | KeyModifierMask::SHIFT | Key::D);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8853)

## `editor/editor_2d`

```cpp
ED_SHORTCUT_OVERRIDE("editor/editor_2d", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::KEY_1);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L9005)

## `editor/editor_3d`

```cpp
ED_SHORTCUT_OVERRIDE("editor/editor_3d", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::KEY_2);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L9006)

## `editor/editor_assetlib`

```cpp
ED_SHORTCUT_OVERRIDE("editor/editor_assetlib", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::KEY_5);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L9009)

## `editor/editor_game`

```cpp
ED_SHORTCUT_OVERRIDE("editor/editor_game", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::KEY_4);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L9008)

## `editor/editor_help`

```cpp
ED_SHORTCUT_OVERRIDE("editor/editor_help", "macos", KeyModifierMask::ALT | Key::SPACE);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8986)

## `editor/editor_script`

```cpp
ED_SHORTCUT_OVERRIDE("editor/editor_script", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::KEY_3);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L9007)

## `editor/editor_settings`

```cpp
ED_SHORTCUT_OVERRIDE("editor/editor_settings", "macos", KeyModifierMask::META + Key::COMMA);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8960)

## `editor/export_as_mesh_library` — Библиотека сеток…

```cpp
ED_SHORTCUT("editor/export_as_mesh_library", TTRC("MeshLibrary..."));
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8952)

## `editor/filter_files` — Фокус на фильтре файловой системы

```cpp
ED_SHORTCUT("editor/filter_files", TTRC("Focus FileSystem Filter"), KeyModifierMask::CMD_OR_CTRL + KeyModifierMask::ALT + Key::P);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8936)

## `editor/fullscreen_mode`

```cpp
ED_SHORTCUT_OVERRIDE("editor/fullscreen_mode", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::F);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8983)

## `editor/group_selected_nodes` — Сгруппировать выбранные узлы

```cpp
ED_SHORTCUT("editor/group_selected_nodes", TTRC("Group Selected Node(s)"), KeyModifierMask::CMD_OR_CTRL | Key::G);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8424)

## `editor/keep_server_open` — Держать сервер отладки открытым

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/keep_server_open", TTRC("Keep Debug Server Open")), SERVER_KEEP_OPEN);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L94)

## `editor/lock_selected_nodes` — Заблокировать выбранные узлы

```cpp
ED_SHORTCUT("editor/lock_selected_nodes", TTRC("Lock Selected Node(s)"), KeyModifierMask::CMD_OR_CTRL | Key::L);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8422)

## `editor/next_frame_embedded_project` — Следующий Кадр

```cpp
ED_SHORTCUT("editor/next_frame_embedded_project", TTRC("Next Frame"), Key::F10);
```

[editor/run/game_view_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/game_view_plugin.cpp#L436)

## `editor/next_tab` — Вкладка следующей сцены

```cpp
ED_SHORTCUT("editor/next_tab", TTRC("Next Scene Tab"), KeyModifierMask::CTRL + Key::TAB);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8934)

## `editor/open_search` — Фокус на строке поиска/фильтра

```cpp
ED_SHORTCUT("editor/open_search", TTRC("Focus Search/Filter Bar"), KeyModifierMask::CMD_OR_CTRL | Key::F);
```

[editor/settings/editor_settings.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/settings/editor_settings.cpp#L1455)

## `editor/pause_running_project` — Приостановить запущенный проект

```cpp
ED_SHORTCUT("editor/pause_running_project", TTRC("Pause Running Project"), Key::F7);
```

[editor/run/editor_run_bar.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_bar.cpp#L635)

```cpp
ED_SHORTCUT_OVERRIDE("editor/pause_running_project", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::Y);
```

[editor/run/editor_run_bar.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_bar.cpp#L636)

## `editor/prev_tab` — Вкладка предыдущей сцены

```cpp
ED_SHORTCUT("editor/prev_tab", TTRC("Previous Scene Tab"), KeyModifierMask::CTRL + KeyModifierMask::SHIFT + Key::TAB);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8935)

## `editor/quit_to_project_list`

```cpp
ED_SHORTCUT_OVERRIDE("editor/quit_to_project_list", "macos", KeyModifierMask::META + KeyModifierMask::CTRL + KeyModifierMask::ALT + Key::Q);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8975)

## `editor/run_current_scene`

```cpp
ED_SHORTCUT_OVERRIDE("editor/run_current_scene", "macos", KeyModifierMask::META | Key::R);
```

[editor/run/editor_run_bar.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_bar.cpp#L667)

## `editor/run_project`

```cpp
ED_SHORTCUT_OVERRIDE("editor/run_project", "macos", KeyModifierMask::META | Key::B);
```

[editor/run/editor_run_bar.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_bar.cpp#L622)

## `editor/run_specific_scene`

```cpp
ED_SHORTCUT_OVERRIDE("editor/run_specific_scene", "macos", KeyModifierMask::META | KeyModifierMask::SHIFT | Key::R);
```

[editor/run/editor_run_bar.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_bar.cpp#L690)

## `editor/show_opened_scenes_list` — Показать список открытых сцен

```cpp
scene_list->set_shortcut(ED_SHORTCUT("editor/show_opened_scenes_list", TTRC("Show Opened Scenes List"), KeyModifierMask::ALT | Key::T));
```

[editor/scene/editor_scene_tabs.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/editor_scene_tabs.cpp#L501)

## `editor/small_deploy_with_network_fs` — Малое развёртывание с сетевой файловой системой

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/small_deploy_with_network_fs", TTRC("Small Deploy with Network Filesystem")), RUN_FILE_SERVER);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L67)

## `editor/stop_running_project` — Остановить запущенный проект

```cpp
ED_SHORTCUT("editor/stop_running_project", TTRC("Stop Running Project"), Key::F8);
```

[editor/run/editor_run_bar.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_bar.cpp#L647)

```cpp
ED_SHORTCUT_OVERRIDE("editor/stop_running_project", "macos", KeyModifierMask::META | Key::PERIOD);
```

[editor/run/editor_run_bar.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_bar.cpp#L648)

## `editor/suspend_resume_embedded_project` — Приостановить/возобновить встроенный проект

```cpp
ED_SHORTCUT("editor/suspend_resume_embedded_project", TTRC("Suspend/Resume Embedded Project"), Key::F9);
```

[editor/run/game_view_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/game_view_plugin.cpp#L433)

```cpp
ED_SHORTCUT_OVERRIDE("editor/suspend_resume_embedded_project", "macos", KeyModifierMask::META | KeyModifierMask::SHIFT | Key::B);
```

[editor/run/game_view_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/game_view_plugin.cpp#L434)

## `editor/sync_scene_changes` — Синхронизация изменений в сценах

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/sync_scene_changes", TTRC("Synchronize Scene Changes")), RUN_LIVE_DEBUG);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L88)

## `editor/sync_script_changes` — Синхронизация изменений в скриптах

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/sync_script_changes", TTRC("Synchronize Script Changes")), RUN_RELOAD_SCRIPTS);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L91)

## `editor/take_screenshot`

```cpp
ED_SHORTCUT_OVERRIDE("editor/take_screenshot", "macos", KeyModifierMask::META | Key::F12);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8980)

## `editor/toggle_selected_nodes_visibility` — Переключить видимость выбранных узлов

```cpp
ED_SHORTCUT("editor/toggle_selected_nodes_visibility", TTRC("Toggle Selected Node(s) Visibility"), Key::H);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8426)

## `editor/ungroup_selected_nodes` — Разгруппировать выбранные узлы

```cpp
ED_SHORTCUT("editor/ungroup_selected_nodes", TTRC("Ungroup Selected Node(s)"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::G);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8425)

## `editor/unlock_selected_nodes` — Разблокировать выбранные узлы

```cpp
ED_SHORTCUT("editor/unlock_selected_nodes", TTRC("Unlock Selected Node(s)"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::L);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L8423)

## `editor/visible_avoidance` — Видимое избегание

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/visible_avoidance", TTRC("Visible Avoidance")), RUN_DEBUG_AVOIDANCE);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L80)

## `editor/visible_canvas_redraw` — Отладка перерисовки CanvasItem

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/visible_canvas_redraw", TTRC("Debug CanvasItem Redraws")), RUN_DEBUG_CANVAS_REDRAW);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L84)

## `editor/visible_collision_shapes` — Видимые формы столкновений

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/visible_collision_shapes", TTRC("Visible Collision Shapes")), RUN_DEBUG_COLLISIONS);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L71)

## `editor/visible_navigation` — Видимая навигация

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/visible_navigation", TTRC("Visible Navigation")), RUN_DEBUG_NAVIGATION);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L77)

## `editor/visible_paths` — Видимые пути

```cpp
debug_menu->add_check_shortcut(ED_SHORTCUT("editor/visible_paths", TTRC("Visible Paths")), RUN_DEBUG_PATHS);
```

[editor/debugger/debugger_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/debugger/debugger_editor_plugin.cpp#L74)

## `filesystem_dock/copy_absolute_path` — Копировать абсолютный путь

```cpp
ED_SHORTCUT("filesystem_dock/copy_absolute_path", TTRC("Copy Absolute Path"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::C);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4440)

## `filesystem_dock/copy_path` — Копировать путь

```cpp
ED_SHORTCUT("filesystem_dock/copy_path", TTRC("Copy Path"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::C);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4439)

## `filesystem_dock/copy_uid` — Копировать UID

```cpp
ED_SHORTCUT("filesystem_dock/copy_uid", TTRC("Copy UID"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | KeyModifierMask::SHIFT | Key::C);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4441)

## `filesystem_dock/delete` — Удалить

```cpp
ED_SHORTCUT("filesystem_dock/delete", TTRC("Delete"), Key::KEY_DELETE);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4443)

## `filesystem_dock/duplicate` — Дублировать…

```cpp
ED_SHORTCUT("filesystem_dock/duplicate", TTRC("Duplicate..."), KeyModifierMask::CMD_OR_CTRL | Key::D);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4442)

## `filesystem_dock/focus_path` — Фокус на пути

```cpp
ED_SHORTCUT("filesystem_dock/focus_path", TTRC("Focus Path"), KeyModifierMask::CMD_OR_CTRL | Key::L);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4458)

## `filesystem_dock/new_folder` — Новая папка…

```cpp
ED_SHORTCUT("filesystem_dock/new_folder", TTRC("New Folder..."), Key::NONE);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4444)

## `filesystem_dock/new_resource` — Новый ресурс…

```cpp
ED_SHORTCUT("filesystem_dock/new_resource", TTRC("New Resource..."), Key::NONE);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4447)

## `filesystem_dock/new_scene` — Новая сцена…

```cpp
ED_SHORTCUT("filesystem_dock/new_scene", TTRC("New Scene..."), Key::NONE);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4445)

## `filesystem_dock/new_script` — Новый скрипт…

```cpp
ED_SHORTCUT("filesystem_dock/new_script", TTRC("New Script..."), Key::NONE);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4446)

## `filesystem_dock/new_textfile` — Новый текстовый файл…

```cpp
ED_SHORTCUT("filesystem_dock/new_textfile", TTRC("New TextFile..."), Key::NONE);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4448)

## `filesystem_dock/open_in_external_program` — Открыть во внешней программе

```cpp
ED_SHORTCUT("filesystem_dock/open_in_external_program", TTRC("Open in External Program"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::E);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4454)

## `filesystem_dock/open_in_terminal` — Открыть в терминале

```cpp
ED_SHORTCUT("filesystem_dock/open_in_terminal", TTRC("Open in Terminal"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::T);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4455)

## `filesystem_dock/rename` — Переименовать…

```cpp
ED_SHORTCUT("filesystem_dock/rename", TTRC("Rename..."), Key::F2);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4449)

```cpp
ED_SHORTCUT_OVERRIDE("filesystem_dock/rename", "macos", Key::ENTER);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4450)

## `filesystem_dock/show_in_explorer` — Открыть в проводнике

```cpp
ED_SHORTCUT("filesystem_dock/show_in_explorer", TTRC("Open in File Manager"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::R);
```

[editor/docks/filesystem_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/filesystem_dock.cpp#L4453)

## `game_view/release_mouse` — Release Mouse

```cpp
ED_SHORTCUT("game_view/release_mouse", TTRC("Release Mouse"), KeyModifierMask::ALT | Key::ESCAPE);
```

[platform/macos/editor/embedded_process_macos.mm](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/platform/macos/editor/embedded_process_macos.mm#L215)

## `grid_map/clear_rotation` — Очистить вращение

```cpp
ED_SHORTCUT("grid_map/clear_rotation", TTRC("Clear Rotation"), KeyModifierMask::ALT | Key::G, true);
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1508)

## `grid_map/cursor_rotate_x` — Поворот курсора по X

```cpp
rotate_x_button->set_shortcut(ED_SHORTCUT("grid_map/cursor_rotate_x", TTRC("Cursor Rotate X"), Key::A, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1661)

## `grid_map/cursor_rotate_y` — Поворот курсора по Y

```cpp
rotate_y_button->set_shortcut(ED_SHORTCUT("grid_map/cursor_rotate_y", TTRC("Cursor Rotate Y"), Key::S, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1670)

## `grid_map/cursor_rotate_z` — Поворот курсора по Z

```cpp
rotate_z_button->set_shortcut(ED_SHORTCUT("grid_map/cursor_rotate_z", TTRC("Cursor Rotate Z"), Key::D, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1679)

## `grid_map/delete_tool` — Удалить

```cpp
delete_action_button->set_shortcut(ED_SHORTCUT("grid_map/delete_tool", TTRC("Delete"), Key::V, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1646)

## `grid_map/duplicate_tool` — Дублировать

```cpp
duplicate_action_button->set_shortcut(ED_SHORTCUT("grid_map/duplicate_tool", TTRC("Duplicate"), Key::C, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1637)

## `grid_map/edit_x_axis` — Изменить ось X

```cpp
ED_SHORTCUT("grid_map/edit_x_axis", TTRC("Edit X Axis"), KeyModifierMask::SHIFT + Key::Z, true);
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1504)

## `grid_map/edit_y_axis` — Изменить ось Y

```cpp
ED_SHORTCUT("grid_map/edit_y_axis", TTRC("Edit Y Axis"), KeyModifierMask::SHIFT + Key::X, true);
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1505)

## `grid_map/edit_z_axis` — Изменить ось Z

```cpp
ED_SHORTCUT("grid_map/edit_z_axis", TTRC("Edit Z Axis"), KeyModifierMask::SHIFT + Key::C, true);
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1506)

## `grid_map/erase_tool` — Ластик

```cpp
erase_mode_button->set_shortcut(ED_SHORTCUT("grid_map/erase_tool", TTRC("Erase"), Key::W, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1582)

## `grid_map/fill_tool` — Заполнить

```cpp
fill_action_button->set_shortcut(ED_SHORTCUT("grid_map/fill_tool", TTRC("Fill"), Key::Z, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1619)

## `grid_map/keep_selected` — Оставить выбранное

```cpp
ED_SHORTCUT("grid_map/keep_selected", TTRC("Keep Selection"));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1507)

## `grid_map/move_tool` — Переместить

```cpp
move_action_button->set_shortcut(ED_SHORTCUT("grid_map/move_tool", TTRC("Move"), Key::X, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1628)

## `grid_map/next_floor` — Следующий этаж

```cpp
ED_SHORTCUT("grid_map/next_floor", TTRC("Next Floor"), Key::KEY_3, true);
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1503)

## `grid_map/paint_tool` — Окрасить

```cpp
paint_mode_button->set_shortcut(ED_SHORTCUT("grid_map/paint_tool", TTRC("Paint"), Key::E, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1593)

## `grid_map/pick_tool` — Выбрать

```cpp
pick_mode_button->set_shortcut(ED_SHORTCUT("grid_map/pick_tool", TTRC("Pick"), Key::R, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1604)

## `grid_map/previous_floor` — Предыдущий этаж

```cpp
ED_SHORTCUT("grid_map/previous_floor", TTRC("Previous Floor"), Key::KEY_1, true);
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1502)

## `grid_map/selection_tool` — Выделение

```cpp
select_mode_button->set_shortcut(ED_SHORTCUT("grid_map/selection_tool", TTRC("Selection"), Key::Q, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1571)

## `grid_map/transform_tool` — Преобразование

```cpp
transform_mode_button->set_shortcut(ED_SHORTCUT("grid_map/transform_tool", TTRC("Transform"), Key::T, true));
```

[modules/gridmap/editor/grid_map_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/editor/grid_map_editor_plugin.cpp#L1558)

## `groups_editor/delete` — Удалить

```cpp
ED_SHORTCUT("groups_editor/delete", TTRC("Delete"), Key::KEY_DELETE);
```

[editor/docks/groups_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/groups_editor.cpp#L894)

## `groups_editor/rename` — Переименовать

```cpp
ED_SHORTCUT("groups_editor/rename", TTRC("Rename"), Key::F2);
```

[editor/docks/groups_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/groups_editor.cpp#L895)

```cpp
ED_SHORTCUT_OVERRIDE("groups_editor/rename", "macos", Key::ENTER);
```

[editor/docks/groups_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/groups_editor.cpp#L896)

## `layout/default` — По умолчанию (переопределено)

```cpp
editor_layouts->add_shortcut(ED_SHORTCUT("layout/default", overridden_default_layout ? TTRC("Default (Overridden)") : TTRC("Default")), LAYOUT_DEFAULT);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L6642)

## `layout/delete` — Удалить макет…

```cpp
editor_layouts->add_shortcut(ED_SHORTCUT("layout/delete", TTRC("Delete Layout...")), LAYOUT_DELETE);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L6632)

## `layout/save` — Сохранить макет…

```cpp
editor_layouts->add_shortcut(ED_SHORTCUT("layout/save", TTRC("Save Layout...")), LAYOUT_SAVE);
```

[editor/editor_node.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/editor_node.cpp#L6631)

## `particles/restart_emission` — Перезапустить излучение

```cpp
popup->add_shortcut(ED_SHORTCUT("particles/restart_emission", TTRC("Restart Emission"), KeyModifierMask::CTRL | Key::R), MENU_RESTART);
```

[editor/scene/particles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/particles_editor_plugin.cpp#L56)

## `project_manager/edit_project` — Редактировать проект

```cpp
open_btn->set_shortcut(ED_SHORTCUT("project_manager/edit_project", TTRC("Edit Project"), KeyModifierMask::CMD_OR_CTRL | Key::E));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1675)

## `project_manager/import_project` — Импортировать проект

```cpp
import_btn->set_shortcut(ED_SHORTCUT("project_manager/import_project", TTRC("Import Project"), KeyModifierMask::CMD_OR_CTRL | Key::I));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1542)

## `project_manager/new_project` — Новый проект

```cpp
create_btn->set_shortcut(ED_SHORTCUT("project_manager/new_project", TTRC("New Project"), KeyModifierMask::CMD_OR_CTRL | Key::N));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1536)

## `project_manager/project_tags` — Управление метками

```cpp
manage_tags_btn->set_shortcut(ED_SHORTCUT("project_manager/project_tags", TTRC("Manage Tags"), KeyModifierMask::CMD_OR_CTRL | Key::T));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1716)

## `project_manager/remove_project` — Удалить проект

```cpp
erase_btn->set_shortcut(ED_SHORTCUT("project_manager/remove_project", TTRC("Remove Project"), Key::KEY_DELETE));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1721)

## `project_manager/rename_project` — Переименовать проект

```cpp
rename_btn->set_shortcut(ED_SHORTCUT("project_manager/rename_project", TTRC("Rename Project"), Key::F2));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1705)

## `project_manager/run_project` — Запустить проект

```cpp
run_btn->set_shortcut(ED_SHORTCUT("project_manager/run_project", TTRC("Run Project"), KeyModifierMask::CMD_OR_CTRL | Key::R));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1698)

## `project_manager/scan_projects` — Сканировать проекты

```cpp
scan_btn->set_shortcut(ED_SHORTCUT("project_manager/scan_projects", TTRC("Scan Projects"), KeyModifierMask::CMD_OR_CTRL | Key::S));
```

[editor/project_manager/project_manager.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/project_manager/project_manager.cpp#L1548)

## `property_editor/collapse_all` — Свернуть все

```cpp
p->add_icon_shortcut(get_editor_theme_icon(SNAME("GuiTreeArrowRight")), ED_SHORTCUT("property_editor/collapse_all", TTRC("Collapse All")), COLLAPSE_ALL);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L577)

## `property_editor/copy_params` — Копировать свойства

```cpp
p->add_shortcut(ED_SHORTCUT("property_editor/copy_params", TTRC("Copy Properties")), OBJECT_COPY_PARAMS);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L594)

## `property_editor/copy_property_path` — Копировать путь к свойству

```cpp
ED_SHORTCUT("property_editor/copy_property_path", TTRC("Copy Property Path"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::C);
```

[editor/inspector/editor_inspector.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/inspector/editor_inspector.cpp#L6305)

## `property_editor/copy_resource` — Копировать ресурс

```cpp
resource_extra_button->get_popup()->add_shortcut(ED_SHORTCUT("property_editor/copy_resource", TTRC("Copy Resource")), RESOURCE_COPY);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L755)

## `property_editor/copy_value` — Копировать значение

```cpp
ED_SHORTCUT("property_editor/copy_value", TTRC("Copy Value"), KeyModifierMask::CMD_OR_CTRL | Key::C);
```

[editor/inspector/editor_inspector.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/inspector/editor_inspector.cpp#L6303)

## `property_editor/expand_all` — Развернуть все

```cpp
p->add_icon_shortcut(get_editor_theme_icon(SNAME("GuiTreeArrowDown")), ED_SHORTCUT("property_editor/expand_all", TTRC("Expand All")), EXPAND_ALL);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L576)

## `property_editor/expand_revertable` — Развернуть изменённые

```cpp
p->add_shortcut(ED_SHORTCUT("property_editor/expand_revertable", TTRC("Expand Non-Default")), EXPAND_REVERTABLE);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L579)

## `property_editor/make_subresources_unique` — Сделать вложенные ресурсы уникальными

```cpp
p->add_shortcut(ED_SHORTCUT("property_editor/make_subresources_unique", TTRC("Make Sub-Resources Unique")), OBJECT_UNIQUE_RESOURCES);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L599)

## `property_editor/open_help` — Открыть документацию

```cpp
open_docs_button->set_shortcut(ED_SHORTCUT("property_editor/open_help", TTRC("Open Documentation")));
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L798)

## `property_editor/paste_params` — Вставить свойства

```cpp
p->add_shortcut(ED_SHORTCUT("property_editor/paste_params", TTRC("Paste Properties")), OBJECT_PASTE_PARAMS);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L595)

## `property_editor/paste_resource` — Редактировать ресурс из буфера обмена

```cpp
resource_extra_button->get_popup()->add_shortcut(ED_SHORTCUT("property_editor/paste_resource", TTRC("Edit Resource from Clipboard")), RESOURCE_EDIT_CLIPBOARD);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L754)

## `property_editor/paste_value` — Вставить значение

```cpp
ED_SHORTCUT("property_editor/paste_value", TTRC("Paste Value"), KeyModifierMask::CMD_OR_CTRL | Key::V);
```

[editor/inspector/editor_inspector.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/inspector/editor_inspector.cpp#L6304)

## `property_editor/show_in_filesystem` — Показать в файловой системе

```cpp
resource_extra_button->get_popup()->add_shortcut(ED_SHORTCUT("property_editor/show_in_filesystem", TTRC("Show in FileSystem")), RESOURCE_SHOW_IN_FILESYSTEM);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L758)

## `property_editor/unref_resource` — Сделать ресурс встроенным

```cpp
resource_extra_button->get_popup()->add_shortcut(ED_SHORTCUT("property_editor/unref_resource", TTRC("Make Resource Built-In")), RESOURCE_MAKE_BUILT_IN);
```

[editor/docks/inspector_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/inspector_dock.cpp#L759)

## `remote_deploy/deploy_to_device_1` — Развернуть на первом устройстве в списке

```cpp
ED_SHORTCUT("remote_deploy/deploy_to_device_1", TTRC("Deploy to First Device in List"), KeyModifierMask::SHIFT | Key::F5);
```

[editor/run/editor_run_native.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_native.cpp#L176)

```cpp
ED_SHORTCUT_OVERRIDE("remote_deploy/deploy_to_device_1", "macos", KeyModifierMask::META | KeyModifierMask::SHIFT | Key::B);
```

[editor/run/editor_run_native.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_native.cpp#L177)

## `remote_deploy/deploy_to_device_2` — Развернуть на втором устройстве в списке

```cpp
ED_SHORTCUT("remote_deploy/deploy_to_device_2", TTRC("Deploy to Second Device in List"));
```

[editor/run/editor_run_native.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_native.cpp#L178)

## `remote_deploy/deploy_to_device_3` — Развернуть на третьем устройстве в списке

```cpp
ED_SHORTCUT("remote_deploy/deploy_to_device_3", TTRC("Deploy to Third Device in List"));
```

[editor/run/editor_run_native.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_native.cpp#L179)

## `remote_deploy/deploy_to_device_4` — Развернуть на четвертом устройстве в списке

```cpp
ED_SHORTCUT("remote_deploy/deploy_to_device_4", TTRC("Deploy to Fourth Device in List"));
```

[editor/run/editor_run_native.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/run/editor_run_native.cpp#L180)

## `scene_import_settings/play_selected_animation` — Воспроизвести/приостановить выбранную анимацию

```cpp
animation_play_button->set_shortcut(ED_SHORTCUT("scene_import_settings/play_selected_animation", TTRC("Selected Animation Play/Pause"), Key::SPACE));
```

[editor/import/3d/scene_import_settings.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/import/3d/scene_import_settings.cpp#L1775)

## `scene_painter/edit_properties` — Редактировать свойства

```cpp
edit_properties_button->set_shortcut(ED_SHORTCUT("scene_painter/edit_properties", TTRC("Edit Properties"), Key::O));
```

[editor/scene/2d/scene_paint_2d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/scene_paint_2d_editor_plugin.cpp#L858)

## `scene_painter/pin_node` — Закрепить узел

```cpp
pin_node_button->set_shortcut(ED_SHORTCUT("scene_painter/pin_node", TTRC("Pin Node"), Key::P));
```

[editor/scene/2d/scene_paint_2d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/scene_paint_2d_editor_plugin.cpp#L827)

## `scene_painter/scene_picker` — Выбор сцены

```cpp
scene_picker_button->set_shortcut(ED_SHORTCUT("scene_painter/scene_picker", TTRC("Scene Picker"), Key::I));
```

[editor/scene/2d/scene_paint_2d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/scene_paint_2d_editor_plugin.cpp#L837)

## `scene_tree/add_child_node` — Добавить дочерний узел…

```cpp
ED_SHORTCUT("scene_tree/add_child_node", TTRC("Add Child Node..."), KeyModifierMask::CMD_OR_CTRL | Key::A);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5019)

## `scene_tree/attach_script` — Прикрепить скрипт…

```cpp
ED_SHORTCUT("scene_tree/attach_script", TTRC("Attach Script..."));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5028)

## `scene_tree/batch_rename` — Групповое переименование…

```cpp
ED_SHORTCUT("scene_tree/batch_rename", TTRC("Batch Rename..."), KeyModifierMask::SHIFT | Key::F2);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5016)

```cpp
ED_SHORTCUT_OVERRIDE("scene_tree/batch_rename", "macos", KeyModifierMask::SHIFT | Key::ENTER);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5017)

## `scene_tree/change_node_type` — Изменить тип…

```cpp
ED_SHORTCUT("scene_tree/change_node_type", TTRC("Change Type..."));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5027)

## `scene_tree/copy_node` — Копировать

```cpp
ED_SHORTCUT("scene_tree/copy_node", TTRC("Copy"), KeyModifierMask::CMD_OR_CTRL | Key::C);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5023)

## `scene_tree/copy_node_path` — Копировать путь к узлу

```cpp
ED_SHORTCUT("scene_tree/copy_node_path", TTRC("Copy Node Path"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::C);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5038)

## `scene_tree/cut_node` — Вырезать

```cpp
ED_SHORTCUT("scene_tree/cut_node", TTRC("Cut"), KeyModifierMask::CMD_OR_CTRL | Key::X);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5022)

## `scene_tree/delete` — Удалить

```cpp
ED_SHORTCUT("scene_tree/delete", TTRC("Delete"), Key::KEY_DELETE);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5044)

## `scene_tree/delete_no_confirm` — Удалить (без подтверждения)

```cpp
ED_SHORTCUT("scene_tree/delete_no_confirm", TTRC("Delete (No Confirm)"), KeyModifierMask::SHIFT | Key::KEY_DELETE);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5043)

## `scene_tree/detach_script` — Открепить скрипт

```cpp
ED_SHORTCUT("scene_tree/detach_script", TTRC("Detach Script"));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5030)

## `scene_tree/duplicate` — Дублировать

```cpp
ED_SHORTCUT("scene_tree/duplicate", TTRC("Duplicate"), KeyModifierMask::CMD_OR_CTRL | Key::D);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5033)

## `scene_tree/expand_collapse_all` — Развернуть/свернуть ветку

```cpp
ED_SHORTCUT("scene_tree/expand_collapse_all", TTRC("Expand/Collapse Branch"));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5021)

## `scene_tree/extend_script` — Расширить скрипт…

```cpp
ED_SHORTCUT("scene_tree/extend_script", TTRC("Extend Script..."));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5029)

## `scene_tree/instantiate_scene` — Инстанцировать дочернюю сцену…

```cpp
ED_SHORTCUT("scene_tree/instantiate_scene", TTRC("Instantiate Child Scene..."), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::A);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5020)

## `scene_tree/make_root` — Сделать корнем сцены

```cpp
ED_SHORTCUT("scene_tree/make_root", TTRC("Make Scene Root"));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5036)

## `scene_tree/move_down` — Переместить вниз

```cpp
ED_SHORTCUT("scene_tree/move_down", TTRC("Move Down"), KeyModifierMask::CMD_OR_CTRL | Key::DOWN);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5032)

## `scene_tree/move_up` — Переместить вверх

```cpp
ED_SHORTCUT("scene_tree/move_up", TTRC("Move Up"), KeyModifierMask::CMD_OR_CTRL | Key::UP);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5031)

## `scene_tree/open_scene_in_editor` — Открыть сцену в редакторе

```cpp
ED_SHORTCUT_ARRAY("scene_tree/open_scene_in_editor", TTRC("Open Scene in Editor"), { int32_t(Key::SLASH), int32_t(KeyModifierMask::SHIFT | Key::COLON) });
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5042)

## `scene_tree/paste_node` — Вставить (как дочерний)

```cpp
ED_SHORTCUT("scene_tree/paste_node", TTRC("Paste (as Child)"), KeyModifierMask::CMD_OR_CTRL | Key::V);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5024)

## `scene_tree/paste_node_as_replacement` — Вставить с заменой

```cpp
ED_SHORTCUT("scene_tree/paste_node_as_replacement", TTRC("Paste as Replacement"), KeyModifierMask::ALT | Key::V);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5026)

## `scene_tree/paste_node_as_sibling` — Вставить как одноуровневый элемент

```cpp
ED_SHORTCUT("scene_tree/paste_node_as_sibling", TTRC("Paste as Sibling"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::V);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5025)

## `scene_tree/rename` — Переименовать

```cpp
ED_SHORTCUT("scene_tree/rename", TTRC("Rename"), Key::F2);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5013)

```cpp
ED_SHORTCUT_OVERRIDE("scene_tree/rename", "macos", Key::ENTER);
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5014)

## `scene_tree/reparent` — Переподчинить…

```cpp
ED_SHORTCUT("scene_tree/reparent", TTRC("Reparent..."));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5034)

## `scene_tree/reparent_to_new_node` — Переподчинить новому узлу…

```cpp
ED_SHORTCUT("scene_tree/reparent_to_new_node", TTRC("Reparent to New Node..."));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5035)

## `scene_tree/save_branch_as_scene` — Сохранить ветку как сцену…

```cpp
ED_SHORTCUT("scene_tree/save_branch_as_scene", TTRC("Save Branch as Scene..."));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5037)

## `scene_tree/show_in_file_system` — Показать в файловой системе

```cpp
ED_SHORTCUT("scene_tree/show_in_file_system", TTRC("Show in FileSystem"));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5039)

## `scene_tree/toggle_editable_children` — Включить или отключить редактируемые дочерние элементы

```cpp
ED_SHORTCUT("scene_tree/toggle_editable_children", TTRC("Toggle Editable Children"));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5041)

## `scene_tree/toggle_unique_name` — Включить или отключить доступ как к уникальному имени

```cpp
ED_SHORTCUT("scene_tree/toggle_unique_name", TTRC("Toggle Access as Unique Name"));
```

[editor/docks/scene_tree_dock.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/docks/scene_tree_dock.cpp#L5040)

## `script_editor/clear_recent` — Очистить недавние скрипты

```cpp
ED_SHORTCUT("script_editor/clear_recent", TTRC("Clear Recent Scripts"));
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4430)

## `script_editor/close_all` — Закрыть всё

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/close_all", TTRC("Close All")), FILE_MENU_CLOSE_ALL);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3995)

## `script_editor/close_docs` — Закрыть документацию

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/close_docs", TTRC("Close Docs")), FILE_MENU_CLOSE_DOCS);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3998)

## `script_editor/close_file` — Закрыть

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/close_file", TTRC("Close"), KeyModifierMask::CMD_OR_CTRL | Key::W), FILE_MENU_CLOSE);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3994)

## `script_editor/close_other_tabs` — Закрыть другие вкладки

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/close_other_tabs", TTRC("Close Other Tabs")), FILE_MENU_CLOSE_OTHER_TABS);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3996)

## `script_editor/close_tabs_below` — Закрыть вкладки внизу

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/close_tabs_below", TTRC("Close Tabs Below")), FILE_MENU_CLOSE_TABS_BELOW);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3997)

## `script_editor/copy_path` — Скопировать путь к файлу

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/copy_path", TTRC("Copy File Path")), FILE_MENU_COPY_PATH);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3966)

## `script_editor/copy_uid` — Скопировать UID файла

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/copy_uid", TTRC("Copy File UID")), FILE_MENU_COPY_UID);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3967)

## `script_editor/find` — Найти…

```cpp
search_popup->add_shortcut(ED_SHORTCUT("script_editor/find", TTRC("Find..."), KeyModifierMask::CMD_OR_CTRL | Key::F), HELP_SEARCH_FIND);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3467)

## `script_editor/find_next` — Найти следующее совпадение

```cpp
search_popup->add_shortcut(ED_SHORTCUT("script_editor/find_next", TTRC("Find Next"), Key::F3), HELP_SEARCH_FIND_NEXT);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3468)

## `script_editor/find_previous` — Найти предыдущее совпадение

```cpp
search_popup->add_shortcut(ED_SHORTCUT("script_editor/find_previous", TTRC("Find Previous"), KeyModifierMask::SHIFT | Key::F3), HELP_SEARCH_FIND_PREVIOUS);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3469)

## `script_editor/history_next` — Следующий в журнале

```cpp
ED_SHORTCUT_ARRAY("script_editor/history_next", TTRC("History Next"),
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3976)

```cpp
ED_SHORTCUT_OVERRIDE("script_editor/history_next", "macos", KeyModifierMask::ALT | KeyModifierMask::META | Key::RIGHT);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3980)

## `script_editor/history_previous` — Предыдущий в журнале

```cpp
ED_SHORTCUT_ARRAY("script_editor/history_previous", TTRC("History Previous"),
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3972)

```cpp
ED_SHORTCUT_OVERRIDE("script_editor/history_previous", "macos", KeyModifierMask::ALT | KeyModifierMask::META | Key::LEFT);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3979)

## `script_editor/import_theme` — Импортировать тему…

```cpp
theme_submenu->add_shortcut(ED_SHORTCUT("script_editor/import_theme", TTRC("Import Theme...")), THEME_IMPORT);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3985)

## `script_editor/new` — Новый скрипт…

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/new", TTRC("New Script..."), KeyModifierMask::CMD_OR_CTRL | Key::N), FILE_MENU_NEW_SCRIPT);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3947)

## `script_editor/new_textfile` — Новый текстовый файл…

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/new_textfile", TTRC("New Text File..."), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::N), FILE_MENU_NEW_TEXTFILE);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3948)

## `script_editor/next_script` — Следующий скрипт

```cpp
ED_SHORTCUT("script_editor/next_script", TTRC("Next Script"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::PERIOD);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3934)

## `script_editor/open` — Открыть…

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/open", TTRC("Open...")), FILE_MENU_OPEN);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3949)

## `script_editor/prev_script` — Предыдущий скрипт

```cpp
ED_SHORTCUT("script_editor/prev_script", TTRC("Previous Script"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::COMMA);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3935)

## `script_editor/reload_script_soft` — Мягко перезагрузить скрипт инструмента

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/reload_script_soft", TTRC("Soft Reload Tool Script"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::R), FILE_MENU_SOFT_RELOAD_TOOL);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3965)

## `script_editor/reload_theme` — Перезагрузить тему

```cpp
theme_submenu->add_shortcut(ED_SHORTCUT("script_editor/reload_theme", TTRC("Reload Theme")), THEME_RELOAD);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3986)

## `script_editor/reopen_closed_script` — Открыть закрытый скрипт

```cpp
ED_SHORTCUT("script_editor/reopen_closed_script", TTRC("Reopen Closed Script"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::T);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4429)

## `script_editor/replace_in_files` — Заменить в файлах…

```cpp
ED_SHORTCUT("script_editor/replace_in_files", TTRC("Replace in Files..."), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::R);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4431)

## `script_editor/reset_zoom` — Сбросить масштабирование

```cpp
ED_SHORTCUT_ARRAY("script_editor/reset_zoom", TTRC("Reset Zoom"),
```

[editor/gui/code_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/gui/code_editor.cpp#L1953)

## `script_editor/run_file` — Запустить

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/run_file", TTRC("Run"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::X), FILE_MENU_RUN);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4001)

## `script_editor/save` — Сохранить

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/save", TTRC("Save"), KeyModifierMask::ALT | KeyModifierMask::CMD_OR_CTRL | Key::S), FILE_MENU_SAVE);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3960)

## `script_editor/save_all` — Сохранить всё

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/save_all", TTRC("Save All"), KeyModifierMask::SHIFT | KeyModifierMask::ALT | Key::S), FILE_MENU_SAVE_ALL);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3962)

```cpp
ED_SHORTCUT_OVERRIDE("script_editor/save_all", "macos", KeyModifierMask::META | KeyModifierMask::CTRL | Key::S);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3963)

## `script_editor/save_as` — Сохранить как…

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/save_as", TTRC("Save As...")), FILE_MENU_SAVE_AS);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3961)

## `script_editor/save_theme_as` — Сохранить тему как…

```cpp
theme_submenu->add_shortcut(ED_SHORTCUT("script_editor/save_theme_as", TTRC("Save Theme As...")), THEME_SAVE_AS);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3991)

## `script_editor/show_in_file_system` — Показать в файловой системе

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/show_in_file_system", TTRC("Show in FileSystem")), FILE_MENU_SHOW_IN_FILE_SYSTEM);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3968)

## `script_editor/toggle_files_panel` — Включить или отключить панель файлов

```cpp
file_menu->get_popup()->add_shortcut(ED_SHORTCUT("script_editor/toggle_files_panel", TTRC("Toggle Files Panel"), KeyModifierMask::CMD_OR_CTRL | Key::BACKSLASH), FILE_MENU_TOGGLE_FILES_PANEL);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4004)

## `script_editor/window_move_down` — Переместить вниз

```cpp
ED_SHORTCUT("script_editor/window_move_down", TTRC("Move Down"), KeyModifierMask::SHIFT | KeyModifierMask::ALT | Key::DOWN);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3932)

## `script_editor/window_move_up` — Переместить вверх

```cpp
ED_SHORTCUT("script_editor/window_move_up", TTRC("Move Up"), KeyModifierMask::SHIFT | KeyModifierMask::ALT | Key::UP);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3931)

## `script_editor/window_sort` — Сортировать

```cpp
ED_SHORTCUT("script_editor/window_sort", TTRC("Sort"));
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L3930)

## `script_editor/zoom_in` — Приблизить

```cpp
ED_SHORTCUT("script_editor/zoom_in", TTRC("Zoom In"), KeyModifierMask::CMD_OR_CTRL | Key::EQUAL);
```

[editor/gui/code_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/gui/code_editor.cpp#L1951)

## `script_editor/zoom_out` — Отдалить

```cpp
ED_SHORTCUT("script_editor/zoom_out", TTRC("Zoom Out"), KeyModifierMask::CMD_OR_CTRL | Key::MINUS);
```

[editor/gui/code_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/gui/code_editor.cpp#L1952)

## `script_text_editor/auto_indent` — Автоотступ

```cpp
ED_SHORTCUT("script_text_editor/auto_indent", TTRC("Auto Indent"), KeyModifierMask::CMD_OR_CTRL | Key::I);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2633)

## `script_text_editor/capitalize` — С Заглавных Букв

```cpp
ED_SHORTCUT("script_text_editor/capitalize", TTRC("Capitalize"), KeyModifierMask::SHIFT | Key::F6);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4435)

## `script_text_editor/contextual_help` — Контекстная справка

```cpp
ED_SHORTCUT("script_text_editor/contextual_help", TTRC("Contextual Help"), KeyModifierMask::ALT | Key::F1);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2649)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/contextual_help", "macos", KeyModifierMask::ALT | KeyModifierMask::SHIFT | Key::SPACE);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2650)

## `script_text_editor/convert_indent_to_spaces` — Преобразовать отступ в пробелы

```cpp
ED_SHORTCUT("script_text_editor/convert_indent_to_spaces", TTRC("Convert Indent to Spaces"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::Y);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2631)

## `script_text_editor/convert_indent_to_tabs` — Преобразовать отступ в табуляцию

```cpp
ED_SHORTCUT("script_text_editor/convert_indent_to_tabs", TTRC("Convert Indent to Tabs"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::I);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2632)

## `script_text_editor/convert_to_lowercase` — нижний регистр

```cpp
ED_SHORTCUT("script_text_editor/convert_to_lowercase", TTRC("Lowercase"), KeyModifierMask::SHIFT | Key::F5);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4434)

## `script_text_editor/convert_to_uppercase` — ВЕРХНИЙ РЕГИСТР

```cpp
ED_SHORTCUT("script_text_editor/convert_to_uppercase", TTRC("Uppercase"), KeyModifierMask::SHIFT | Key::F4);
```

[editor/script/script_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_editor_plugin.cpp#L4433)

## `script_text_editor/create_code_region` — Создать область кода

```cpp
ED_SHORTCUT("script_text_editor/create_code_region", TTRC("Create Code Region"), KeyModifierMask::ALT | Key::R);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2621)

## `script_text_editor/delete_line` — Удалить строку

```cpp
ED_SHORTCUT("script_text_editor/delete_line", TTRC("Delete Line"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::K);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2609)

## `script_text_editor/duplicate_lines` — Дублировать строки

```cpp
ED_SHORTCUT("script_text_editor/duplicate_lines", TTRC("Duplicate Lines"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::DOWN);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2625)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/duplicate_lines", "macos", KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::DOWN);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2626)

## `script_text_editor/duplicate_selection` — Дублировать выделенное

```cpp
ED_SHORTCUT("script_text_editor/duplicate_selection", TTRC("Duplicate Selection"), KeyModifierMask::SHIFT | KeyModifierMask::CTRL | Key::D);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2623)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/duplicate_selection", "macos", KeyModifierMask::SHIFT | KeyModifierMask::META | Key::C);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2624)

## `script_text_editor/evaluate_selection` — Вычислить выделенное

```cpp
ED_SHORTCUT("script_text_editor/evaluate_selection", TTRC("Evaluate Selection"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::E);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2627)

## `script_text_editor/find_next` — Найти следующее совпадение

```cpp
ED_SHORTCUT("script_text_editor/find_next", TTRC("Find Next"), Key::F3);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2637)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/find_next", "macos", KeyModifierMask::META | Key::G);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2638)

## `script_text_editor/find_previous` — Найти предыдущее совпадение

```cpp
ED_SHORTCUT("script_text_editor/find_previous", TTRC("Find Previous"), KeyModifierMask::SHIFT | Key::F3);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2640)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/find_previous", "macos", KeyModifierMask::META | KeyModifierMask::SHIFT | Key::G);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2641)

## `script_text_editor/fold_all_lines` — Свернуть все строки

```cpp
ED_SHORTCUT("script_text_editor/fold_all_lines", TTRC("Fold All Lines"), Key::NONE);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2620)

## `script_text_editor/goto_function` — Перейти к функции…

```cpp
ED_SHORTCUT("script_text_editor/goto_function", TTRC("Go to Function..."), KeyModifierMask::ALT | KeyModifierMask::CTRL | Key::F);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2660)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/goto_function", "macos", KeyModifierMask::CTRL | KeyModifierMask::META | Key::J);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2661)

## `script_text_editor/goto_line` — Перейти к строке…

```cpp
ED_SHORTCUT("script_text_editor/goto_line", TTRC("Go to Line..."), KeyModifierMask::CMD_OR_CTRL | Key::G);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2663)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/goto_line", "macos", KeyModifierMask::CMD_OR_CTRL | Key::L);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2664)

## `script_text_editor/goto_next_bookmark` — Перейти к следующей закладке

```cpp
ED_SHORTCUT("script_text_editor/goto_next_bookmark", TTRC("Go to Next Bookmark"), KeyModifierMask::CMD_OR_CTRL | Key::B);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2654)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/goto_next_bookmark", "macos", KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | KeyModifierMask::ALT | Key::B);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2655)

## `script_text_editor/goto_next_breakpoint` — Перейти к следующей точке останова

```cpp
ED_SHORTCUT("script_text_editor/goto_next_breakpoint", TTRC("Go to Next Breakpoint"), KeyModifierMask::CTRL | Key::PERIOD);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2672)

## `script_text_editor/goto_previous_bookmark` — Перейти к предыдущей закладке

```cpp
ED_SHORTCUT("script_text_editor/goto_previous_bookmark", TTRC("Go to Previous Bookmark"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::B);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2657)

## `script_text_editor/goto_previous_breakpoint` — Перейти к предыдущей точке останова

```cpp
ED_SHORTCUT("script_text_editor/goto_previous_breakpoint", TTRC("Go to Previous Breakpoint"), KeyModifierMask::CTRL | Key::COMMA);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2673)

## `script_text_editor/goto_symbol` — Поиск

```cpp
ED_SHORTCUT("script_text_editor/goto_symbol", TTRC("Lookup Symbol"));
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2665)

## `script_text_editor/indent` — Отступ

```cpp
ED_SHORTCUT("script_text_editor/indent", TTRC("Indent"), Key::NONE);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2615)

## `script_text_editor/join_lines` — Соединить линии

```cpp
ED_SHORTCUT("script_text_editor/join_lines", TTRC("Join Lines"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::J);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2610)

## `script_text_editor/move_down` — Переместить вниз

```cpp
ED_SHORTCUT("script_text_editor/move_down", TTRC("Move Down"), KeyModifierMask::ALT | Key::DOWN);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2608)

## `script_text_editor/move_up` — Переместить вверх

```cpp
ED_SHORTCUT("script_text_editor/move_up", TTRC("Move Up"), KeyModifierMask::ALT | Key::UP);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2607)

## `script_text_editor/remove_all_bookmarks` — Удалить все закладки

```cpp
ED_SHORTCUT("script_text_editor/remove_all_bookmarks", TTRC("Remove All Bookmarks"), Key::NONE);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2658)

## `script_text_editor/remove_all_breakpoints` — Удалить все точки останова

```cpp
ED_SHORTCUT("script_text_editor/remove_all_breakpoints", TTRC("Remove All Breakpoints"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::F9);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2670)

## `script_text_editor/replace`

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/replace", "macos", KeyModifierMask::ALT | KeyModifierMask::META | Key::F);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2644)

## `script_text_editor/replace_in_files` — Заменить в файлах…

```cpp
ED_SHORTCUT("script_text_editor/replace_in_files", TTRC("Replace in Files..."), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::R);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2646)

## `script_text_editor/show_tooltip` — Показать всплывающую подсказку

```cpp
ED_SHORTCUT("script_text_editor/show_tooltip", TTRC("Show Tooltip"), KeyModifierMask::ALT | Key::SLASH, true);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2648)

## `script_text_editor/toggle_bookmark` — Переключить закладку

```cpp
ED_SHORTCUT("script_text_editor/toggle_bookmark", TTRC("Toggle Bookmark"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::B);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2652)

## `script_text_editor/toggle_breakpoint` — Переключить точку останова

```cpp
ED_SHORTCUT("script_text_editor/toggle_breakpoint", TTRC("Toggle Breakpoint"), Key::F9);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2667)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/toggle_breakpoint", "macos", KeyModifierMask::META | KeyModifierMask::SHIFT | Key::B);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2668)

## `script_text_editor/toggle_comment` — Переключить комментарий

```cpp
ED_SHORTCUT_ARRAY("script_text_editor/toggle_comment", TTRC("Toggle Comment"), { int32_t(KeyModifierMask::CMD_OR_CTRL | Key::K), int32_t(KeyModifierMask::CMD_OR_CTRL | Key::SLASH), int32_t(KeyModifierMask::CMD_OR_CTRL | Key::KP_DIVIDE), int32_t(KeyModifierMask::CMD_OR_CTRL | Key::NUMBERSIGN) });
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2617)

## `script_text_editor/toggle_fold_line` — Свернуть/развернуть строку

```cpp
ED_SHORTCUT("script_text_editor/toggle_fold_line", TTRC("Fold/Unfold Line"), KeyModifierMask::ALT | Key::F);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2618)

```cpp
ED_SHORTCUT_OVERRIDE("script_text_editor/toggle_fold_line", "macos", KeyModifierMask::CTRL | KeyModifierMask::META | Key::F);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2619)

## `script_text_editor/toggle_word_wrap` — Переключить перенос по словам

```cpp
ED_SHORTCUT("script_text_editor/toggle_word_wrap", TTRC("Toggle Word Wrap"), KeyModifierMask::ALT | Key::Z);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2628)

## `script_text_editor/trim_final_newlines` — Обрезка конечных новых строк

```cpp
ED_SHORTCUT("script_text_editor/trim_final_newlines", TTRC("Trim Final Newlines"), Key::NONE);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2630)

## `script_text_editor/trim_trailing_whitespace` — Обрезать конечные пробелы

```cpp
ED_SHORTCUT("script_text_editor/trim_trailing_whitespace", TTRC("Trim Trailing Whitespace"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::ALT | Key::T);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2629)

## `script_text_editor/unfold_all_lines` — Развернуть все строки

```cpp
ED_SHORTCUT("script_text_editor/unfold_all_lines", TTRC("Unfold All Lines"), Key::NONE);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2622)

## `script_text_editor/unindent` — Убрать отступ

```cpp
ED_SHORTCUT("script_text_editor/unindent", TTRC("Unindent"), KeyModifierMask::SHIFT | Key::TAB);
```

[editor/script/script_text_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/script/script_text_editor.cpp#L2616)

## `shader_editor/copy_path` — Скопировать путь к шейдеру

```cpp
ED_SHORTCUT("shader_editor/copy_path", TTRC("Copy Shader Path"));
```

[editor/shader/shader_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/shader_editor_plugin.cpp#L863)

## `shader_editor/inspect_native_code` — Просмотр кода нативного шейдера…

```cpp
ED_SHORTCUT("shader_editor/inspect_native_code", TTRC("Inspect Native Shader Code..."));
```

[editor/shader/shader_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/shader_editor_plugin.cpp#L862)

## `shader_editor/new` — Новый шейдер…

```cpp
ED_SHORTCUT("shader_editor/new", TTRC("New Shader..."), KeyModifierMask::CMD_OR_CTRL | Key::N);
```

[editor/shader/shader_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/shader_editor_plugin.cpp#L857)

## `shader_editor/new_include` — Новый файл включения шейдера…

```cpp
ED_SHORTCUT("shader_editor/new_include", TTRC("New Shader Include..."), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::N);
```

[editor/shader/shader_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/shader_editor_plugin.cpp#L858)

## `shader_editor/open` — Загрузить файл шейдера…

```cpp
ED_SHORTCUT("shader_editor/open", TTRC("Load Shader File..."), KeyModifierMask::CMD_OR_CTRL | Key::O);
```

[editor/shader/shader_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/shader_editor_plugin.cpp#L859)

## `shader_editor/open_in_inspector` — Открыть файл в инспекторе

```cpp
ED_SHORTCUT("shader_editor/open_in_inspector", TTRC("Open File in Inspector"));
```

[editor/shader/shader_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/shader_editor_plugin.cpp#L861)

## `shader_editor/open_include` — Загрузить файл включения шейдера…

```cpp
ED_SHORTCUT("shader_editor/open_include", TTRC("Load Shader Include File..."), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::O);
```

[editor/shader/shader_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/shader_editor_plugin.cpp#L860)

## `shader_text_editor/goto_next_shader_preview` — Перейти к предварительному просмотру следующего шейдера

```cpp
ED_SHORTCUT("shader_text_editor/goto_next_shader_preview", TTRC("Go to Next Shader Preview"), KeyModifierMask::CTRL | Key::PERIOD);
```

[editor/shader/text_shader_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/text_shader_editor.cpp#L2147)

## `shader_text_editor/goto_previous_shader_preview` — Перейти к предыдущему предварительному просмотру шейдера

```cpp
ED_SHORTCUT("shader_text_editor/goto_previous_shader_preview", TTRC("Go to Previous Shader Preview"), KeyModifierMask::CTRL | Key::COMMA);
```

[editor/shader/text_shader_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/text_shader_editor.cpp#L2148)

## `shader_text_editor/remove_all_shader_previews` — Удалить все предварительные просмотры шейдеров

```cpp
ED_SHORTCUT("shader_text_editor/remove_all_shader_previews", TTRC("Remove All Shader Previews"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::F9);
```

[editor/shader/text_shader_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/text_shader_editor.cpp#L2145)

## `shader_text_editor/toggle_shader_preview` — Переключить предварительный просмотр шейдера

```cpp
ED_SHORTCUT("shader_text_editor/toggle_shader_preview", TTRC("Toggle Shader Preview"), Key::F9);
```

[editor/shader/text_shader_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/text_shader_editor.cpp#L2142)

```cpp
ED_SHORTCUT_OVERRIDE("shader_text_editor/toggle_shader_preview", "macos", KeyModifierMask::META | KeyModifierMask::SHIFT | Key::B);
```

[editor/shader/text_shader_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/shader/text_shader_editor.cpp#L2143)

## `skeleton_3d_editor/all_poses_to_rests` — Применить все позы к покою

```cpp
p->add_shortcut(ED_SHORTCUT("skeleton_3d_editor/all_poses_to_rests", TTRC("Apply All Poses to Rests")), SKELETON_OPTION_ALL_POSES_TO_RESTS);
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1089)

## `skeleton_3d_editor/insert_key_of_all_bones` — Вставить ключ (все кости)

```cpp
key_insert_new_button->set_shortcut(ED_SHORTCUT("skeleton_3d_editor/insert_key_of_all_bones", TTRC("Insert Key (All Bones)"), KeyModifierMask::CMD_OR_CTRL + Key::INSERT));
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1167)

```cpp
key_mod_insert_new_button->set_shortcut(ED_SHORTCUT("skeleton_3d_editor/insert_key_of_all_bones", TTRC("Insert Key (All Bones)"), KeyModifierMask::CMD_OR_CTRL + Key::INSERT));
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1183)

## `skeleton_3d_editor/insert_key_to_existing_tracks` — Вставить ключ (существующие дорожки)

```cpp
key_insert_button->set_shortcut(ED_SHORTCUT("skeleton_3d_editor/insert_key_to_existing_tracks", TTRC("Insert Key (Existing Tracks)"), Key::INSERT));
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1159)

```cpp
key_mod_insert_button->set_shortcut(ED_SHORTCUT("skeleton_3d_editor/insert_key_to_existing_tracks", TTRC("Insert Key (Existing Tracks)"), Key::INSERT));
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1175)

## `skeleton_3d_editor/reset_all_poses` — Сбросить все позы костей

```cpp
p->add_shortcut(ED_SHORTCUT("skeleton_3d_editor/reset_all_poses", TTRC("Reset All Bone Poses")), SKELETON_OPTION_RESET_ALL_POSES);
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1087)

## `skeleton_3d_editor/reset_selected_poses` — Сбросить выбранные позы

```cpp
p->add_shortcut(ED_SHORTCUT("skeleton_3d_editor/reset_selected_poses", TTRC("Reset Selected Poses")), SKELETON_OPTION_RESET_SELECTED_POSES);
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1088)

## `skeleton_3d_editor/selected_poses_to_rests` — Применить выбранные позы к покою

```cpp
p->add_shortcut(ED_SHORTCUT("skeleton_3d_editor/selected_poses_to_rests", TTRC("Apply Selected Poses to Rests")), SKELETON_OPTION_SELECTED_POSES_TO_RESTS);
```

[editor/scene/3d/skeleton_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/skeleton_3d_editor_plugin.cpp#L1090)

## `spatial_editor/1_viewport` — 1 окно

```cpp
p->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/1_viewport", TTRC("1 Viewport"), KeyModifierMask::CMD_OR_CTRL + Key::KEY_1, true), MENU_VIEW_USE_1_VIEWPORT);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10760)

## `spatial_editor/2_viewports` — 2 окна

```cpp
p->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/2_viewports", TTRC("2 Viewports"), KeyModifierMask::CMD_OR_CTRL + Key::KEY_2, true), MENU_VIEW_USE_2_VIEWPORTS);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10761)

## `spatial_editor/2_viewports_alt` — 2 окна (Alt)

```cpp
p->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/2_viewports_alt", TTRC("2 Viewports (Alt)"), KeyModifierMask::ALT + KeyModifierMask::CMD_OR_CTRL + Key::KEY_2, true), MENU_VIEW_USE_2_VIEWPORTS_ALT);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10762)

## `spatial_editor/3_viewports` — 3 окна

```cpp
p->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/3_viewports", TTRC("3 Viewports"), KeyModifierMask::CMD_OR_CTRL + Key::KEY_3, true), MENU_VIEW_USE_3_VIEWPORTS);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10763)

## `spatial_editor/3_viewports_alt` — 3 окна (Alt)

```cpp
p->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/3_viewports_alt", TTRC("3 Viewports (Alt)"), KeyModifierMask::ALT + KeyModifierMask::CMD_OR_CTRL + Key::KEY_3, true), MENU_VIEW_USE_3_VIEWPORTS_ALT);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10764)

## `spatial_editor/4_viewports` — 4 окна

```cpp
p->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/4_viewports", TTRC("4 Viewports"), KeyModifierMask::CMD_OR_CTRL + Key::KEY_4, true), MENU_VIEW_USE_4_VIEWPORTS);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10765)

## `spatial_editor/align_rotation_with_view` — Совместить поворот с видом

```cpp
ED_SHORTCUT("spatial_editor/align_rotation_with_view", TTRC("Align Rotation with View"), KeyModifierMask::ALT + KeyModifierMask::CMD_OR_CTRL + Key::F);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10700)

## `spatial_editor/align_transform_with_view` — Совместить преобразование с видом

```cpp
ED_SHORTCUT_ARRAY("spatial_editor/align_transform_with_view", TTRC("Align Transform with View"),
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10693)

## `spatial_editor/bottom_view` — Вид снизу

```cpp
ED_SHORTCUT("spatial_editor/bottom_view", TTRC("Bottom View"), KeyModifierMask::ALT + Key::KP_7);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10678)

## `spatial_editor/cancel_transform` — Отменить трансформацию

```cpp
ED_SHORTCUT("spatial_editor/cancel_transform", TTRC("Cancel Transformation"), Key::ESCAPE);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6917)

## `spatial_editor/collision_reposition` — Смена размещения при использовании коллизий

```cpp
ED_SHORTCUT("spatial_editor/collision_reposition", TTRC("Reposition Using Collisions"), KeyModifierMask::SHIFT | Key::G);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6921)

## `spatial_editor/configure_snap` — Настроить привязку…

```cpp
p->add_shortcut(ED_SHORTCUT("spatial_editor/configure_snap", TTRC("Configure Snap...")), MENU_TRANSFORM_CONFIGURE_SNAP);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10733)

## `spatial_editor/decrease_fov` — Уменьшить поле зрения

```cpp
ED_SHORTCUT("spatial_editor/decrease_fov", TTRC("Decrease Field of View"), KeyModifierMask::CMD_OR_CTRL + Key::EQUAL); // Usually direct access key for `KEY_PLUS`.
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10702)

## `spatial_editor/focus_origin` — Фокус на начале координат

```cpp
ED_SHORTCUT("spatial_editor/focus_origin", TTRC("Focus Origin"), Key::O);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10691)

## `spatial_editor/focus_selection` — Фокус на выбранном

```cpp
ED_SHORTCUT("spatial_editor/focus_selection", TTRC("Focus Selection"), Key::F);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10692)

## `spatial_editor/freelook_toggle` — Переключить свободный вид

```cpp
ED_SHORTCUT("spatial_editor/freelook_toggle", TTRC("Toggle Freelook"), KeyModifierMask::SHIFT + Key::F);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10701)

## `spatial_editor/front_view` — Вид спереди

```cpp
ED_SHORTCUT("spatial_editor/front_view", TTRC("Front View"), Key::KP_1);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10681)

## `spatial_editor/increase_fov` — Увеличить поле зрения

```cpp
ED_SHORTCUT("spatial_editor/increase_fov", TTRC("Increase Field of View"), KeyModifierMask::CMD_OR_CTRL + Key::MINUS);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10703)

## `spatial_editor/insert_anim_key` — Вставить ключ анимации

```cpp
ED_SHORTCUT("spatial_editor/insert_anim_key", TTRC("Insert Animation Key"), Key::K);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10690)

## `spatial_editor/instant_rotate` — Начать трансформацию вращения

```cpp
ED_SHORTCUT("spatial_editor/instant_rotate", TTRC("Begin Rotate Transformation"));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6919)

## `spatial_editor/instant_scale` — Начать трансформацию масштаба

```cpp
ED_SHORTCUT("spatial_editor/instant_scale", TTRC("Begin Scale Transformation"));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6920)

## `spatial_editor/instant_translate` — Начать трансформацию перемещения

```cpp
ED_SHORTCUT("spatial_editor/instant_translate", TTRC("Begin Translate Transformation"));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6918)

## `spatial_editor/left_view` — Вид слева

```cpp
ED_SHORTCUT("spatial_editor/left_view", TTRC("Left View"), KeyModifierMask::ALT + Key::KP_3);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10682)

## `spatial_editor/local_coords` — Использовать локальное пространство

```cpp
tool_option_button[TOOL_OPT_LOCAL_COORDS]->set_shortcut(ED_SHORTCUT("spatial_editor/local_coords", TTRC("Use Local Space"), Key::T));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10610)

## `spatial_editor/lock_transform_x` — Заблокировать трансформацию по оси X

```cpp
ED_SHORTCUT("spatial_editor/lock_transform_x", TTRC("Lock Transformation to X axis"), Key::X);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6911)

## `spatial_editor/lock_transform_xy` — Заблокировать трансформацию по плоскости XY

```cpp
ED_SHORTCUT("spatial_editor/lock_transform_xy", TTRC("Lock Transformation to XY plane"), KeyModifierMask::SHIFT | Key::Z);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6916)

## `spatial_editor/lock_transform_xz` — Заблокировать трансформацию по плоскости XZ

```cpp
ED_SHORTCUT("spatial_editor/lock_transform_xz", TTRC("Lock Transformation to XZ plane"), KeyModifierMask::SHIFT | Key::Y);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6915)

## `spatial_editor/lock_transform_y` — Заблокировать трансформацию по оси Y

```cpp
ED_SHORTCUT("spatial_editor/lock_transform_y", TTRC("Lock Transformation to Y axis"), Key::Y);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6912)

## `spatial_editor/lock_transform_yz` — Заблокировать трансформацию по плоскости YZ

```cpp
ED_SHORTCUT("spatial_editor/lock_transform_yz", TTRC("Lock Transformation to YZ plane"), KeyModifierMask::SHIFT | Key::X);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6914)

## `spatial_editor/lock_transform_z` — Заблокировать трансформацию по оси Z

```cpp
ED_SHORTCUT("spatial_editor/lock_transform_z", TTRC("Lock Transformation to Z axis"), Key::Z);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6913)

## `spatial_editor/measure` — Режим измерения

```cpp
tool_button[TOOL_RULER]->set_shortcut(ED_SHORTCUT("spatial_editor/measure", TTRC("Ruler Mode"), Key::M));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10600)

## `spatial_editor/orbit_view_180` — Вид с орбиты 180

```cpp
ED_SHORTCUT("spatial_editor/orbit_view_180", TTRC("Orbit View 180"), Key::KP_9);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10688)

## `spatial_editor/orbit_view_down` — Вид с орбиты вниз

```cpp
ED_SHORTCUT("spatial_editor/orbit_view_down", TTRC("Orbit View Down"), Key::KP_2);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10684)

## `spatial_editor/orbit_view_left` — Вид с орбиты влево

```cpp
ED_SHORTCUT("spatial_editor/orbit_view_left", TTRC("Orbit View Left"), Key::KP_4);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10685)

## `spatial_editor/orbit_view_right` — Вид с орбиты вправо

```cpp
ED_SHORTCUT("spatial_editor/orbit_view_right", TTRC("Orbit View Right"), Key::KP_6);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10686)

## `spatial_editor/orbit_view_up` — Вид с орбиты вверх

```cpp
ED_SHORTCUT("spatial_editor/orbit_view_up", TTRC("Orbit View Up"), Key::KP_8);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10687)

## `spatial_editor/preserve_children_transform` — Сохранить положение дочерних узлов

```cpp
tool_option_button[TOOL_OPT_PRESERVE_CHILDREN_TRANSFORM]->set_shortcut(ED_SHORTCUT("spatial_editor/preserve_children_transform", TTRC("Preserve Children Transform"), Key::P));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10637)

## `spatial_editor/rear_view` — Вид сзади

```cpp
ED_SHORTCUT("spatial_editor/rear_view", TTRC("Rear View"), KeyModifierMask::ALT + Key::KP_1);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10680)

## `spatial_editor/reset_fov` — Сбросить поле зрения к значению по умолчанию

```cpp
ED_SHORTCUT("spatial_editor/reset_fov", TTRC("Reset Field of View to Default"), KeyModifierMask::CMD_OR_CTRL + Key::KEY_0);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10704)

## `spatial_editor/reset_transform_position` — Сбросить позицию

```cpp
ED_SHORTCUT("spatial_editor/reset_transform_position", TTRC("Reset Position"), KeyModifierMask::ALT + Key::W);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6922)

## `spatial_editor/reset_transform_rotation` — Сбросить вращение

```cpp
ED_SHORTCUT("spatial_editor/reset_transform_rotation", TTRC("Reset Rotation"), KeyModifierMask::ALT + Key::E);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6923)

## `spatial_editor/reset_transform_scale` — Сбросить масштаб

```cpp
ED_SHORTCUT("spatial_editor/reset_transform_scale", TTRC("Reset Scale"), KeyModifierMask::ALT + Key::R);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6924)

## `spatial_editor/right_view` — Вид справа

```cpp
ED_SHORTCUT("spatial_editor/right_view", TTRC("Right View"), Key::KP_3);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10683)

## `spatial_editor/settings` — Настройки…

```cpp
p->add_shortcut(ED_SHORTCUT("spatial_editor/settings", TTRC("Settings...")), MENU_VIEW_CAMERA_SETTINGS);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10782)

## `spatial_editor/snap` — Использовать привязки

```cpp
tool_option_button[TOOL_OPT_USE_SNAP]->set_shortcut(ED_SHORTCUT("spatial_editor/snap", TTRC("Use Snap"), Key::Y));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10619)

## `spatial_editor/snap_to_floor` — Привязать объект к полу

```cpp
p->add_shortcut(ED_SHORTCUT("spatial_editor/snap_to_floor", TTRC("Snap Object to Floor"), Key::PAGEDOWN), MENU_SNAP_TO_FLOOR);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10717)

## `spatial_editor/switch_perspective_orthogonal` — Переключение перспективного/ортогонального вида

```cpp
ED_SHORTCUT("spatial_editor/switch_perspective_orthogonal", TTRC("Switch Perspective/Orthogonal View"), Key::KP_5);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10689)

## `spatial_editor/toggle_camera_preview` — Переключить превью камеры

```cpp
preview_camera->set_shortcut(ED_SHORTCUT("spatial_editor/toggle_camera_preview", TTRC("Toggle Camera Preview"), KeyModifierMask::CTRL | Key::P));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6939)

## `spatial_editor/toggle_pilot_preview` — Переключить режим пилота в режиме предварительного просмотра

```cpp
pilot_camera->set_shortcut(ED_SHORTCUT("spatial_editor/toggle_pilot_preview", TTRC("Toggle Pilot Mode in Preview")));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6949)

## `spatial_editor/tool_move` — Режим перемещения

```cpp
tool_button[TOOL_MODE_MOVE]->set_shortcut(ED_SHORTCUT("spatial_editor/tool_move", TTRC("Move Mode"), Key::W, true));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10514)

## `spatial_editor/tool_rotate` — Режим вращения

```cpp
tool_button[TOOL_MODE_ROTATE]->set_shortcut(ED_SHORTCUT("spatial_editor/tool_rotate", TTRC("Rotate Mode"), Key::E, true));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10524)

## `spatial_editor/tool_scale` — Режим масштабирования

```cpp
tool_button[TOOL_MODE_SCALE]->set_shortcut(ED_SHORTCUT("spatial_editor/tool_scale", TTRC("Scale Mode"), Key::R, true));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10534)

## `spatial_editor/tool_select` — Режим выделения

```cpp
tool_button[TOOL_MODE_SELECT]->set_shortcut(ED_SHORTCUT("spatial_editor/tool_select", TTRC("Select Mode"), Key::V, true));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10544)

## `spatial_editor/tool_transform` — Режим трансформации

```cpp
tool_button[TOOL_MODE_TRANSFORM]->set_shortcut(ED_SHORTCUT("spatial_editor/tool_transform", TTRC("Transform Mode"), Key::Q, true));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10503)

## `spatial_editor/top_view` — Вид сверху

```cpp
ED_SHORTCUT("spatial_editor/top_view", TTRC("Top View"), Key::KP_7);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10679)

## `spatial_editor/trackball` — Использовать трекбол

```cpp
tool_option_button[TOOL_OPT_USE_TRACKBALL]->set_shortcut(ED_SHORTCUT("spatial_editor/trackball", TTRC("Use Trackball"), Key::U));
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10628)

## `spatial_editor/transform_dialog` — Окно преобразования…

```cpp
p->add_shortcut(ED_SHORTCUT("spatial_editor/transform_dialog", TTRC("Transform Dialog...")), MENU_TRANSFORM_DIALOG);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10718)

## `spatial_editor/vertex_snap` — Привязка вершин

```cpp
ED_SHORTCUT("spatial_editor/vertex_snap", TTRC("Vertex Snap"), Key::B);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10721)

## `spatial_editor/view_audio_doppler` — Включить эффект Доплера

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_audio_doppler", TTRC("Enable Doppler")), VIEW_AUDIO_DOPPLER);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6890)

## `spatial_editor/view_audio_listener` — Прослушиватель звука

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_audio_listener", TTRC("Audio Listener")), VIEW_AUDIO_LISTENER);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6889)

## `spatial_editor/view_cinematic_preview` — Кинематографический предварительный просмотр

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_cinematic_preview", TTRC("Cinematic Preview")), VIEW_CINEMATIC_PREVIEW);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6896)

## `spatial_editor/view_display_lighting` — Режим освещения

```cpp
view_display_menu->get_popup()->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/view_display_lighting", TTRC("Display Lighting")), VIEW_DISPLAY_LIGHTING);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6814)

## `spatial_editor/view_display_normal` — Обычный режим

```cpp
view_display_menu->get_popup()->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/view_display_normal", TTRC("Display Normal")), VIEW_DISPLAY_NORMAL);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6811)

## `spatial_editor/view_display_overdraw` — Режим просвечивания

```cpp
view_display_menu->get_popup()->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/view_display_overdraw", TTRC("Display Overdraw")), VIEW_DISPLAY_OVERDRAW);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6813)

## `spatial_editor/view_display_unshaded` — Режим без теней

```cpp
view_display_menu->get_popup()->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/view_display_unshaded", TTRC("Display Unshaded")), VIEW_DISPLAY_UNSHADED);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6815)

## `spatial_editor/view_display_wireframe` — Режим каркаса

```cpp
view_display_menu->get_popup()->add_radio_check_shortcut(ED_SHORTCUT("spatial_editor/view_display_wireframe", TTRC("Display Wireframe")), VIEW_DISPLAY_WIREFRAME);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6812)

## `spatial_editor/view_environment` — Окружение

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_environment", TTRC("View Environment")), VIEW_ENVIRONMENT);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6879)

## `spatial_editor/view_fps` — Время кадра

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_fps", TTRC("View Frame Time")), VIEW_FRAME_TIME);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6884)

## `spatial_editor/view_gizmos` — Гизмо

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_gizmos", TTRC("View Gizmos")), VIEW_GIZMOS);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6880)

## `spatial_editor/view_grid` — Отображать сетку

```cpp
p->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_grid", TTRC("View Grid"), Key::NUMBERSIGN), MENU_VIEW_GRID);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10776)

## `spatial_editor/view_grid_lines` — Отображать сетку

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_grid_lines", TTRC("View Grid")), VIEW_GRID);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6882)

## `spatial_editor/view_half_resolution` — Половинное разрешение

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_half_resolution", TTRC("Half Resolution")), VIEW_HALF_RESOLUTION);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6887)

## `spatial_editor/view_information` — Информация

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_information", TTRC("View Information")), VIEW_INFORMATION);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6883)

## `spatial_editor/view_lock_rotation` — Блокировать вращение вида

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_lock_rotation", TTRC("Lock View Rotation")), VIEW_LOCK_ROTATION);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6808)

## `spatial_editor/view_origin` — Отображать начало координат

```cpp
p->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_origin", TTRC("View Origin")), MENU_VIEW_ORIGIN);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L10775)

## `spatial_editor/view_transform_gizmo` — Просмотр преобразования гизмо

```cpp
view_display_menu->get_popup()->add_check_shortcut(ED_SHORTCUT("spatial_editor/view_transform_gizmo", TTRC("View Transform Gizmo")), VIEW_TRANSFORM_GIZMO);
```

[editor/scene/3d/node_3d_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/3d/node_3d_editor_plugin.cpp#L6881)

## `sprite_frames/copy` — Копировать кадры

```cpp
copy->set_shortcut(ED_SHORTCUT("sprite_frames/copy", TTRC("Copy Frame(s)"), KeyModifierMask::CMD_OR_CTRL | Key::C));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2487)

## `sprite_frames/copy_animation` — Копировать анимацию

```cpp
copy_anim->set_shortcut(ED_SHORTCUT("sprite_frames/copy_animation", TTRC("Copy Animation"), KeyModifierMask::CMD_OR_CTRL | Key::C));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2278)

## `sprite_frames/cut_animation` — Вырезать анимацию

```cpp
cut_anim->set_shortcut(ED_SHORTCUT("sprite_frames/cut_animation", TTRC("Cut Animation"), KeyModifierMask::CMD_OR_CTRL | Key::X));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2276)

## `sprite_frames/delete` — Удалить кадр

```cpp
delete_frame->set_shortcut(ED_SHORTCUT("sprite_frames/delete", TTRC("Delete Frame"), Key::KEY_DELETE));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2485)

## `sprite_frames/delete_animation` — Удалить анимацию

```cpp
delete_anim->set_shortcut(ED_SHORTCUT("sprite_frames/delete_animation", TTRC("Delete Animation"), Key::KEY_DELETE));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2282)

## `sprite_frames/duplicate_animation` — Дублировать анимацию

```cpp
duplicate_anim->set_shortcut(ED_SHORTCUT("sprite_frames/duplicate_animation", TTRC("Duplicate Animation"), KeyModifierMask::CMD_OR_CTRL | Key::D));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2274)

## `sprite_frames/empty_after` — Вставить пустой (после выделенного)

```cpp
empty_after->set_shortcut(ED_SHORTCUT("sprite_frames/empty_after", TTRC("Insert Empty (After Selected)"), KeyModifierMask::ALT | Key::RIGHT));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2493)

## `sprite_frames/empty_before` — Вставить пустой (до выделенного)

```cpp
empty_before->set_shortcut(ED_SHORTCUT("sprite_frames/empty_before", TTRC("Insert Empty (Before Selected)"), KeyModifierMask::ALT | Key::LEFT));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2491)

## `sprite_frames/load_from_file` — Добавить кадр из файла

```cpp
load->set_shortcut(ED_SHORTCUT("sprite_frames/load_from_file", TTRC("Add Frame from File"), KeyModifierMask::CMD_OR_CTRL | Key::O));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2481)

## `sprite_frames/load_from_sheet` — Добавить кадры из таблицы спрайтов

```cpp
load_sheet->set_shortcut(ED_SHORTCUT("sprite_frames/load_from_sheet", TTRC("Add Frames from Sprite Sheet"), KeyModifierMask::CMD_OR_CTRL | KeyModifierMask::SHIFT | Key::O));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2483)

## `sprite_frames/move_left` — Переместить кадр влево

```cpp
move_up->set_shortcut(ED_SHORTCUT("sprite_frames/move_left", TTRC("Move Frame Left"), KeyModifierMask::CMD_OR_CTRL | Key::LEFT));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2495)

## `sprite_frames/move_right` — Переместить кадр вправо

```cpp
move_down->set_shortcut(ED_SHORTCUT("sprite_frames/move_right", TTRC("Move Frame Right"), KeyModifierMask::CMD_OR_CTRL | Key::RIGHT));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2497)

## `sprite_frames/new_animation` — Добавить анимацию

```cpp
add_anim->set_shortcut(ED_SHORTCUT("sprite_frames/new_animation", TTRC("Add Animation"), KeyModifierMask::CMD_OR_CTRL | Key::N));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2272)

## `sprite_frames/paste` — Вставить кадры

```cpp
paste->set_shortcut(ED_SHORTCUT("sprite_frames/paste", TTRC("Paste Frame(s)"), KeyModifierMask::CMD_OR_CTRL | Key::V));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2489)

## `sprite_frames/paste_animation` — Вставить анимацию

```cpp
paste_anim->set_shortcut(ED_SHORTCUT("sprite_frames/paste_animation", TTRC("Paste Animation"), KeyModifierMask::CMD_OR_CTRL | Key::V));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2280)

## `sprite_frames/play_animation` — Воспроизвести анимацию

```cpp
play_from->set_shortcut(ED_SHORTCUT("sprite_frames/play_animation", TTRC("Play Animation"), Key::D));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2479)

## `sprite_frames/play_animation_backwards` — Воспроизвести анимацию в обратном направлении

```cpp
play_bw_from->set_shortcut(ED_SHORTCUT("sprite_frames/play_animation_backwards", TTRC("Play Animation Backwards"), Key::A));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2475)

## `sprite_frames/play_animation_from_end` — Воспроизвести анимацию в обратном направлении с конца

```cpp
play_bw->set_shortcut(ED_SHORTCUT("sprite_frames/play_animation_from_end", TTRC("Play Animation Backwards from End"), KeyModifierMask::SHIFT + Key::A));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2476)

## `sprite_frames/play_animation_from_start` — Воспроизвести выбранную анимацию с начала

```cpp
play->set_shortcut(ED_SHORTCUT("sprite_frames/play_animation_from_start", TTRC("Play Animation from Start"), KeyModifierMask::SHIFT + Key::D));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2478)

## `sprite_frames/stop_animation` — Пауза/Остановка анимации

```cpp
stop->set_shortcut(ED_SHORTCUT("sprite_frames/stop_animation", TTRC("Pause/Stop Animation"), Key::S));
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2477)

## `sprite_frames/zoom_in` — Приблизить

```cpp
zoom_in->set_shortcut(ED_SHORTCUT_ARRAY("sprite_frames/zoom_in", TTRC("Zoom In"),
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2503)

## `sprite_frames/zoom_out` — Отдалить

```cpp
zoom_out->set_shortcut(ED_SHORTCUT_ARRAY("sprite_frames/zoom_out", TTRC("Zoom Out"),
```

[editor/scene/sprite_frames_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/sprite_frames_editor_plugin.cpp#L2500)

## `tiles_editor/bucket_tool` — Инструмент Заливка

```cpp
ED_SHORTCUT("tiles_editor/bucket_tool", TTRC("Bucket Tool"), Key::B);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L311)

## `tiles_editor/cancel` — Отмена

```cpp
ED_SHORTCUT("tiles_editor/cancel", TTRC("Cancel"), Key::ESCAPE);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L305)

## `tiles_editor/copy` — Копировать

```cpp
ED_SHORTCUT("tiles_editor/copy", TTRC("Copy"), KeyModifierMask::CMD_OR_CTRL | Key::C);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L303)

## `tiles_editor/cut` — Вырезать

```cpp
ED_SHORTCUT("tiles_editor/cut", TTRC("Cut"), KeyModifierMask::CMD_OR_CTRL | Key::X);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L302)

## `tiles_editor/delete` — Удалить

```cpp
ED_SHORTCUT("tiles_editor/delete", TTRC("Delete"), Key::KEY_DELETE);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L306)

## `tiles_editor/eraser` — Инструмент Ластик

```cpp
ED_SHORTCUT("tiles_editor/eraser", TTRC("Eraser Tool"), Key::E);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L312)

## `tiles_editor/flip_tile_horizontal` — Перевернуть тайл по горизонтали

```cpp
transform_button_flip_h->set_shortcut(ED_SHORTCUT("tiles_editor/flip_tile_horizontal", TTRC("Flip Tile Horizontally"), Key::C));
```

[editor/scene/2d/tiles/tile_map_layer_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tile_map_layer_editor.cpp#L2311)

## `tiles_editor/flip_tile_vertical` — Перевернуть тайл по вертикали

```cpp
transform_button_flip_v->set_shortcut(ED_SHORTCUT("tiles_editor/flip_tile_vertical", TTRC("Flip Tile Vertically"), Key::V));
```

[editor/scene/2d/tiles/tile_map_layer_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tile_map_layer_editor.cpp#L2319)

## `tiles_editor/line_tool` — Инструмент Линия

```cpp
ED_SHORTCUT("tiles_editor/line_tool", TTRC("Line Tool"), Key::L);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L309)

## `tiles_editor/paint_tool` — Инструмент рисования

```cpp
ED_SHORTCUT("tiles_editor/paint_tool", TTRC("Paint Tool"), Key::D);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L308)

## `tiles_editor/paste` — Вставить

```cpp
ED_SHORTCUT("tiles_editor/paste", TTRC("Paste"), KeyModifierMask::CMD_OR_CTRL | Key::V);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L304)

## `tiles_editor/picker` — Инструмент выбора

```cpp
ED_SHORTCUT("tiles_editor/picker", TTRC("Picker Tool"), Key::P);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L313)

## `tiles_editor/rect_tool` — Инструмент Прямоугольник

```cpp
ED_SHORTCUT("tiles_editor/rect_tool", TTRC("Rect Tool"), Key::R);
```

[editor/scene/2d/tiles/tiles_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tiles_editor_plugin.cpp#L310)

## `tiles_editor/rotate_tile_left` — Повернуть тайл влево

```cpp
transform_button_rotate_left->set_shortcut(ED_SHORTCUT("tiles_editor/rotate_tile_left", TTRC("Rotate Tile Left"), Key::Z));
```

[editor/scene/2d/tiles/tile_map_layer_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tile_map_layer_editor.cpp#L2295)

## `tiles_editor/rotate_tile_right` — Повернуть тайл вправо

```cpp
transform_button_rotate_right->set_shortcut(ED_SHORTCUT("tiles_editor/rotate_tile_right", TTRC("Rotate Tile Right"), Key::X));
```

[editor/scene/2d/tiles/tile_map_layer_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tile_map_layer_editor.cpp#L2303)

## `tiles_editor/select_next_layer` — Выбрать следующий слой карты тайлов

```cpp
ED_SHORTCUT("tiles_editor/select_next_layer", TTRC("Select Next Tile Map Layer"), Key::PAGEDOWN);
```

[editor/scene/2d/tiles/tile_map_layer_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tile_map_layer_editor.cpp#L4528)

## `tiles_editor/select_previous_layer` — Выбрать предыдущий слой карты тайлов

```cpp
ED_SHORTCUT("tiles_editor/select_previous_layer", TTRC("Select Previous Tile Map Layer"), Key::PAGEUP);
```

[editor/scene/2d/tiles/tile_map_layer_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tile_map_layer_editor.cpp#L4529)

## `tiles_editor/selection_tool` — Инструмент выделения

```cpp
select_tool_button->set_shortcut(ED_SHORTCUT("tiles_editor/selection_tool", TTRC("Selection Tool"), Key::S));
```

[editor/scene/2d/tiles/tile_map_layer_editor.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/scene/2d/tiles/tile_map_layer_editor.cpp#L2210)

## `version_control/commit` — Коммит

```cpp
ED_SHORTCUT("version_control/commit", TTRC("Commit"), KeyModifierMask::CMD_OR_CTRL | Key::ENTER);
```

[editor/version_control/version_control_editor_plugin.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/editor/version_control/version_control_editor_plugin.cpp#L1341)
