# Записи 2109001–2110000

[По модулям](README.md) · [Предыдущий том](symbols-2109.md) · [Следующий том](symbols-2111.md)

<a id="sym-2109001"></a>

## _graph_has_event_node

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 277 · function

```
bool _graph_has_event_node(self, graph: unreal.RigVMGraph, event_struct_name: str)
```

AST · строки 277–284

```
278 Операция — """Helper that checks if a graph contains a specific event node."""
279 Записывает в nodes значение ControlRigTools.list_nodes(self.control_rig, graph)
280 Цикл — for node in nodes
281   Записывает в struct значение node.get_script_struct()
282   Если struct and struct.get_name() == event_struct_name
283     Возвращает True
284 Возвращает False
```

<a id="sym-2109002"></a>

## test_event_type_values

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 290 · function

```
test_event_type_values(self)
```

AST · строки 290–294

```
291 Операция — """Ensures that EventType has correct integer values."""
292 Вызывает self.assertEqual(EventType.FORWARD_SOLVE.value, 0)
293 Вызывает self.assertEqual(EventType.BACKWARD_SOLVE.value, 1)
294 Вызывает self.assertEqual(EventType.INTERACTION.value, 2)
```

<a id="sym-2109003"></a>

## test_event_type_members

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 296 · function

```
test_event_type_members(self)
```

AST · строки 296–300

```
297 Операция — """Ensures that EventType has all expected members."""
298 Вызывает self.assertTrue(hasattr(EventType, 'FORWARD_SOLVE'))
299 Вызывает self.assertTrue(hasattr(EventType, 'BACKWARD_SOLVE'))
300 Вызывает self.assertTrue(hasattr(EventType, 'INTERACTION'))
```

<a id="sym-2109004"></a>

## test_get_hierarchy_with_none

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 306 · function

```
test_get_hierarchy_with_none(self)
```

AST · строки 306–309

```
307 Операция — """Ensures that _get_hierarchy raises ValueError for None input."""
308 В контексте — with self.assertRaises(ValueError)
309   Вызывает ControlRigTools._get_hierarchy(None)
```

<a id="sym-2109005"></a>

## test_section_condition_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_conditions.py, строка 15 · function

```
test_section_condition_roundtrip(self)
```

AST · строки 15–34

```
16 Операция — """Set, get, and clear a condition on a section."""
17 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
18 Если not bindings
19   Вызывает self.skipTest('No bindings in sequence')
20 Записывает в tracks значение SequencerTools.get_tracks_on_binding(bindings[0])
21 Если not tracks
22   Вызывает self.skipTest('No tracks on binding')
23 Записывает в sections значение tracks[0].get_sections()
24 Если not sections
25   Вызывает self.skipTest('No sections on track')
26 Записывает в section значение sections[0]
27 Вызывает self.assertEqual(SequencerConditionTools.get_section_condition(section), "")
28 Вызывает SequencerConditionTools.set_section_condition( section, '/Script/MovieSceneTracks.MovieScenePlatformCondition' )
31 Записывает в cond значение SequencerConditionTools.get_section_condition(section)
32 Вызывает self.assertIn('PlatformCondition', cond)
33 Вызывает SequencerConditionTools.clear_section_condition(section)
34 Вызывает self.assertEqual(SequencerConditionTools.get_section_condition(section), "")
```

<a id="sym-2109006"></a>

## test_track_condition_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_conditions.py, строка 36 · function

```
test_track_condition_roundtrip(self)
```

AST · строки 36–52

```
37 Операция — """Set, get, and clear a condition on a track."""
38 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
39 Если not bindings
40   Вызывает self.skipTest('No bindings in sequence')
41 Записывает в tracks значение SequencerTools.get_tracks_on_binding(bindings[0])
42 Если not tracks
43   Вызывает self.skipTest('No tracks on binding')
44 Записывает в track значение tracks[0]
45 Вызывает self.assertEqual(SequencerConditionTools.get_track_condition(track), "")
46 Вызывает SequencerConditionTools.set_track_condition( track, '/Script/MovieSceneTracks.MovieScenePlatformCondition' )
49 Записывает в cond значение SequencerConditionTools.get_track_condition(track)
50 Вызывает self.assertIn('PlatformCondition', cond)
51 Вызывает SequencerConditionTools.clear_track_condition(track)
52 Вызывает self.assertEqual(SequencerConditionTools.get_track_condition(track), "")
```

<a id="sym-2109007"></a>

## test_track_row_condition_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_conditions.py, строка 54 · function

```
test_track_row_condition_roundtrip(self)
```

AST · строки 54–70

```
55 Операция — """Set, get, and clear a condition on a track row."""
56 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
57 Если not bindings
58   Вызывает self.skipTest('No bindings in sequence')
59 Записывает в tracks значение SequencerTools.get_tracks_on_binding(bindings[0])
60 Если not tracks
61   Вызывает self.skipTest('No tracks on binding')
62 Записывает в track значение tracks[0]
63 Вызывает self.assertEqual(SequencerConditionTools.get_track_row_condition(track, 0), "")
64 Вызывает SequencerConditionTools.set_track_row_condition( track, 0, '/Script/MovieSceneTracks.MovieScenePlatformCondition' )
67 Записывает в cond значение SequencerConditionTools.get_track_row_condition(track, 0)
68 Вызывает self.assertIn('PlatformCondition', cond)
69 Вызывает SequencerConditionTools.clear_track_row_condition(track, 0)
70 Вызывает self.assertEqual(SequencerConditionTools.get_track_row_condition(track, 0), "")
```

<a id="sym-2109008"></a>

## setUpClass

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 47 · function

```
setUpClass(cls)
```

AST · строки 47–128

```
51 Записывает в mesh_path значение resolve_mannequin_mesh_path()
52 Если mesh_path is None
53   Выбрасывает исключение — raise unittest.SkipTest( 'No skeletal mesh available from candidates: ' + ', '.join(MANNEQUIN_MESH_CANDIDATES) )
57 Записывает в cr_asset_path значение first_loadable_asset(_CR_ASSET_CANDIDATES)
58 Если cr_asset_path is None
59   Выбрасывает исключение — raise unittest.SkipTest( 'No Control Rig asset available from candidates: ' + ', '.join(_CR_ASSET_CANDIDATES) )
63 Записывает в cls._cr_asset_path значение cr_asset_path
64 Вызывает super().setUpClass()
65 Записывает в cls._stack значение ExitStack()
66 Записывает в test_folder значение cls._stack.enter_context(create_temp_folder())
68 Записывает в cls._sequence значение SequencerTools.create_level_sequence( test_folder, 'CRTestSequence' )
71 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.open_level_sequence( cls._sequence )
74 Вызывает SequencerTools.set_playback_range(cls._sequence, 0, 120)
76 Записывает в mesh значение unreal.load_asset(mesh_path)
77 Записывает в cls._actor значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.SkeletalMeshActor, unreal.Vector(0, 0, 0), unreal.Rotator(0, 0, 0), )
82 Записывает в skel_comp значение cls._actor.get_editor_property('skeletal_mesh_component')
83 Вызывает skel_comp.set_skeletal_mesh_asset(mesh)
85 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
88 Записывает в bindings значение subsystem.add_actors([cls._actor])
89 Записывает в cls._binding значение bindings[0]
92 Записывает в result значение json.loads( SequencerControlRigTools.find_or_create_track( cls._sequence, cls._binding, cr_asset_path ) )
99 Записывает в rigs значение unreal.ControlRigSequencerLibrary.get_control_rigs(cls._sequence)
100 Если rigs
101   Записывает в cls._cr_class_path значение str(rigs[0].control_rig.get_class().get_path_name())
102   Записывает в cr_section значение rigs[0].track.get_section_to_key()
103   Если cr_section
104     Вызывает cr_section.set_range(0, 120)
105 Иначе
106   Записывает в cls._cr_class_path значение cr_asset_path
109 Если rigs
110   Вызывает rigs[0].control_rig.request_construction()
111 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.force_update()
118 Защищённый блок — try
119   Записывает в controls значение json.loads(SequencerControlRigTools.get_controls_info( cls._sequence, cls._cr_class_path))
121   Обработчик исключения — except Exception
122     Записывает в controls значение []
123 Цикл — for ctrl in controls
124   Если ctrl.get('name') == 'global_ctrl'
125     Записывает в cls._workhorse_control значение 'global_ctrl'
126     Выходит из ближайшего цикла или switch — break
127 Если not cls._workhorse_control and controls
128   Записывает в cls._workhorse_control значение controls[0].get('name')
```

<a id="sym-2109009"></a>

## tearDownClass

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 131 · function

```
tearDownClass(cls)
```

AST · строки 131–154

```
132 Защищённый блок — try
133   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.empty_selection()
134   Обработчик исключения — except Exception
135     Операция — pass
136 Защищённый блок — try
137   Записывает в editor_actor_sub значение unreal.get_editor_subsystem( unreal.EditorActorSubsystem )
140   Вызывает editor_actor_sub.clear_actor_selection_set()
141   Обработчик исключения — except Exception
142     Операция — pass
143 Защищённый блок — try
144   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.close_level_sequence()
145   Обработчик исключения — except Exception
146     Операция — pass
147 Если cls._actor
148   Вызывает cls._actor.destroy_actor()
149 Записывает в cls._sequence значение None
150 Записывает в cls._binding значение None
151 Записывает в cls._actor значение None
152 Если cls._stack
153   Вызывает cls._stack.close()
154 Вызывает super().tearDownClass()
```

<a id="sym-2109010"></a>

## sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 157 · function

```
sequence(self)
```

AST · строки 157–158

```
158 Возвращает self.__class__._sequence
```

<a id="sym-2109011"></a>

## binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 161 · function

```
binding(self)
```

AST · строки 161–162

```
162 Возвращает self.__class__._binding
```

<a id="sym-2109012"></a>

## workhorse_control

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 165 · function

```
workhorse_control(self)
```

AST · строки 165–166

```
166 Возвращает self.__class__._workhorse_control
```

<a id="sym-2109013"></a>

## _require_workhorse_control

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 168 · function

```
_require_workhorse_control(self)
```

AST · строки 168–171

```
169 Если not self.workhorse_control
170   Вызывает self.skipTest('No control resolved on this rig')
171 Возвращает self.workhorse_control
```

<a id="sym-2109014"></a>

## _expect_log_error

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 173 · function

```
_expect_log_error(self, pattern)
```

AST · строки 173–189

```
174 Операция — """Suppress a LogControlRig:Error so it doesn't fail the test.

    UE Automation flags log errors as test failures. CR APIs log errors
    on rigs that don't expose certain features (e.g. 'Can not find
    Space Channel' on rigs without space switching, 'No Anim Layers' on
    rigs not in layered mode). Per AddExpectedError docs:
      > 0  = must match exactly N times (failure if not)
      == 0 = must match one or more times (NOT a suppress!)
      < 0  = silently ignored
    Pass occurrences=-1 so the test passes whether the error fires or not.
    """
185 Защищённый блок — try
186   Вызывает unreal.AutomationLibrary.add_expected_log_error( pattern, occurrences=-1, exact_match=False, is_regex=True)
188   Обработчик исключения — except Exception
189     Операция — pass
```

<a id="sym-2109015"></a>

## _get_cr_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 191 · function

```
_get_cr_section(self)
```

AST · строки 191–202

```
192 Операция — """Helper: get the first section from the CR track."""
193 Записывает в cr_info значение json.loads(SequencerControlRigTools.get_control_rigs(self.sequence))
194 Вызывает self.assertGreaterEqual(len(cr_info), 1)
196 Цикл — for b in SequencerTools.get_bindings(self.sequence)
197   Цикл — for t in SequencerTools.get_tracks_on_binding(b)
198     Если isinstance(t, unreal.MovieSceneControlRigParameterTrack)
199       Записывает в sections значение SequencerTools.get_sections(t)
200       Если sections
201         Возвращает sections[0]
202 Вызывает self.fail('No Control Rig section found on the sequence.')
```

<a id="sym-2109016"></a>

## test_find_or_create_cr_track

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 204 · function

```
test_find_or_create_cr_track(self)
```

AST · строки 204–207

```
205 Операция — """Ensures that find_or_create_track adds a CR to the sequence."""
206 Записывает в cr_info значение json.loads(SequencerControlRigTools.get_control_rigs(self.sequence))
207 Вызывает self.assertGreaterEqual(len(cr_info), 1)
```

<a id="sym-2109017"></a>

## test_cr_transform_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 209 · function

```
test_cr_transform_roundtrip(self)
```

AST · строки 209–232

```
210 Операция — """Ensures that our wrapper correctly detects EulerTransform controls
    and dispatches set/get to the right API. Also verifies that
    set_transform does not error."""
214 Записывает в rig значение SequencerControlRigTools._find_rig(self.sequence, self._cr_class_path)
215 Записывает в ctrl_type значение SequencerControlRigTools._get_control_type(rig, self.workhorse_control)
216 Вызывает self.assertEqual(ctrl_type, unreal.RigControlType.EULER_TRANSFORM)
219 Вызывает SequencerControlRigTools.set_transform( self.sequence, self._cr_class_path, self.workhorse_control, 10, location_x=100.0, location_y=200.0, location_z=300.0, rotation_yaw=30.0, set_key=True )
226 Записывает в result_str значение SequencerControlRigTools.get_transform( self.sequence, self._cr_class_path, self.workhorse_control, 10 )
229 Записывает в result значение json.loads(result_str)
230 Вызывает self.assertIn('location', result)
231 Вызывает self.assertIn('rotation', result)
232 Вызывает self.assertIn('x', result['location'])
```

<a id="sym-2109018"></a>

## test_cr_masking

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 239 · function

```
test_cr_masking(self)
```

AST · строки 239–253

```
240 Операция — """Ensures that control mask visibility can be toggled."""
241 Записывает в section значение self._get_cr_section()
242 Вызывает SequencerControlRigTools.show_all_controls(section)
243 Вызывает self.assertTrue( SequencerControlRigTools.get_controls_mask(section, self.workhorse_control) )
246 Вызывает SequencerControlRigTools.set_controls_mask(section, [self.workhorse_control], False)
247 Вызывает self.assertFalse( SequencerControlRigTools.get_controls_mask(section, self.workhorse_control) )
250 Вызывает SequencerControlRigTools.show_all_controls(section)
251 Вызывает self.assertTrue( SequencerControlRigTools.get_controls_mask(section, self.workhorse_control) )
```

<a id="sym-2109019"></a>

## test_cr_layered_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 255 · function

```
test_cr_layered_mode(self)
```

AST · строки 255–268

```
256 Операция — """Ensures that layered mode can be toggled on a CR track."""
257 Вызывает SequencerControlRigTools.set_layered_mode( self.sequence, self._cr_asset_path, True )
260 Вызывает self.assertTrue( SequencerControlRigTools.is_layered_control_rig(self.sequence, self._cr_asset_path) )
263 Вызывает SequencerControlRigTools.set_layered_mode( self.sequence, self._cr_asset_path, False )
266 Вызывает self.assertFalse( SequencerControlRigTools.is_layered_control_rig(self.sequence, self._cr_asset_path) )
```

<a id="sym-2109020"></a>

## test_cr_priority_order

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 270 · function

```
test_cr_priority_order(self)
```

AST · строки 270–278

```
271 Операция — """Ensures that priority order can be set and read back."""
272 Вызывает SequencerControlRigTools.set_priority_order( self.sequence, self._cr_asset_path, 42 )
275 Записывает в result значение SequencerControlRigTools.get_priority_order( self.sequence, self._cr_asset_path )
278 Вызывает self.assertEqual(result, 42)
```

<a id="sym-2109021"></a>

## _find_control_of_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 284 · function

```
_find_control_of_type(self, desired_type)
```

AST · строки 284–292

```
285 Операция — """Helper: find a control name of the given type on the CR rig."""
286 Записывает в info_str значение SequencerControlRigTools.get_controls_info( self.sequence, self._cr_class_path)
288 Записывает в info значение json.loads(info_str)
289 Цикл — for ctrl in info
290   Если ctrl['type'] == desired_type
291     Возвращает ctrl['name']
292 Возвращает None
```

<a id="sym-2109022"></a>

## test_cr_float

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 294 · function

```
test_cr_float(self)
```

AST · строки 294–306

```
295 Операция — """Ensures that float set/get works on a Float control with value verification."""
296 Записывает в ctrl значение self._find_control_of_type('FLOAT')
297 Если not ctrl
298   Вызывает self.skipTest('No Float control on this rig')
299 Вызывает SequencerControlRigTools.set_float( self.sequence, self._cr_class_path, ctrl, 5, value=1.5, set_key=True )
303 Записывает в result значение SequencerControlRigTools.get_float( self.sequence, self._cr_class_path, ctrl, 5 )
306 Вызывает self.assertIsInstance(result, float)
```

<a id="sym-2109023"></a>

## test_cr_bool

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 308 · function

```
test_cr_bool(self)
```

AST · строки 308–320

```
309 Операция — """Ensures that bool set/get works on a Bool control with value verification."""
310 Записывает в ctrl значение self._find_control_of_type('BOOL')
311 Если not ctrl
312   Вызывает self.skipTest('No Bool control on this rig')
313 Вызывает SequencerControlRigTools.set_bool( self.sequence, self._cr_class_path, ctrl, 5, value=True, set_key=True )
317 Записывает в result значение SequencerControlRigTools.get_bool( self.sequence, self._cr_class_path, ctrl, 5 )
320 Вызывает self.assertIsInstance(result, bool)
```

<a id="sym-2109024"></a>

## test_cr_int

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 322 · function

```
test_cr_int(self)
```

AST · строки 322–334

```
323 Операция — """Ensures that integer set/get works on an Integer control."""
324 Записывает в ctrl значение self._find_control_of_type('INTEGER')
325 Если not ctrl
326   Вызывает self.skipTest('No Integer control on this rig')
327 Вызывает SequencerControlRigTools.set_int( self.sequence, self._cr_class_path, ctrl, 5, value=1, set_key=True )
331 Записывает в result значение SequencerControlRigTools.get_int( self.sequence, self._cr_class_path, ctrl, 5 )
334 Вызывает self.assertEqual(result, 1)
```

<a id="sym-2109025"></a>

## test_cr_position

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 336 · function

```
test_cr_position(self)
```

AST · строки 336–349

```
337 Операция — """Ensures that position set/get works on a Position control."""
338 Записывает в ctrl значение self._find_control_of_type('POSITION')
339 Если not ctrl
340   Вызывает self.skipTest('No Position control on this rig')
341 Вызывает SequencerControlRigTools.set_position( self.sequence, self._cr_class_path, ctrl, 5, x=10.0, y=20.0, z=30.0, set_key=True )
345 Записывает в result значение json.loads(SequencerControlRigTools.get_position( self.sequence, self._cr_class_path, ctrl, 5))
347 Вызывает self.assertAlmostEqual(result['x'], 10.0, places=0)
348 Вызывает self.assertAlmostEqual(result['y'], 20.0, places=0)
349 Вызывает self.assertAlmostEqual(result['z'], 30.0, places=0)
```

<a id="sym-2109026"></a>

## test_cr_rotator

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 351 · function

```
test_cr_rotator(self)
```

AST · строки 351–376

```
352 Операция — """Exercises the rotator API surface on a Rotator control.

    Verifies set_rotator does not error and get_rotator returns a
    well-formed pitch/yaw/roll dict of floats. The standard mannequin
    rigs only expose Rotator-typed controls as IK-orient handles whose
    keyed values are filtered or composed by the rig's IK solve, so we
    cannot assert arbitrary 3-axis round-trip equality without coupling
    the test to a specific custom rig. Round-trip semantics for keyed
    Sequencer values are covered by the Transform-control tests.
    """
362 Записывает в ctrl значение self._find_control_of_type('ROTATOR')
363 Если not ctrl
364   Вызывает self.skipTest('No Rotator control on this rig')
365 Вызывает SequencerControlRigTools.set_rotator( self.sequence, self._cr_class_path, ctrl, 5, pitch=10.0, yaw=20.0, roll=30.0, set_key=True )
369 Записывает в result значение json.loads(SequencerControlRigTools.get_rotator( self.sequence, self._cr_class_path, ctrl, 5))
371 Вызывает self.assertIn('pitch', result)
372 Вызывает self.assertIn('yaw', result)
373 Вызывает self.assertIn('roll', result)
374 Вызывает self.assertIsInstance(result['pitch'], float)
375 Вызывает self.assertIsInstance(result['yaw'], float)
376 Вызывает self.assertIsInstance(result['roll'], float)
```

<a id="sym-2109027"></a>

## test_cr_scale

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 378 · function

```
test_cr_scale(self)
```

AST · строки 378–391

```
379 Операция — """Ensures that scale set/get works on a Scale control."""
380 Записывает в ctrl значение self._find_control_of_type('SCALE')
381 Если not ctrl
382   Вызывает self.skipTest('No Scale control on this rig')
383 Вызывает SequencerControlRigTools.set_scale( self.sequence, self._cr_class_path, ctrl, 5, x=1.0, y=2.0, z=3.0, set_key=True )
387 Записывает в result значение json.loads(SequencerControlRigTools.get_scale( self.sequence, self._cr_class_path, ctrl, 5))
389 Вызывает self.assertAlmostEqual(result['x'], 1.0, places=0)
390 Вызывает self.assertAlmostEqual(result['y'], 2.0, places=0)
391 Вызывает self.assertAlmostEqual(result['z'], 3.0, places=0)
```

<a id="sym-2109028"></a>

## test_cr_euler_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 393 · function

```
test_cr_euler_transform(self)
```

AST · строки 393–408

```
394 Операция — """Ensures that EulerTransform set/get works with value verification."""
395 Записывает в ctrl значение self._find_control_of_type('EULER_TRANSFORM')
396 Если not ctrl
397   Вызывает self.skipTest('No EulerTransform control on this rig')
398 Вызывает SequencerControlRigTools.set_euler_transform( self.sequence, self._cr_class_path, ctrl, 15, location_x=50.0, location_y=60.0, location_z=70.0, rotation_pitch=5.0, rotation_yaw=10.0, rotation_roll=15.0, set_key=True )
404 Записывает в result значение json.loads(SequencerControlRigTools.get_euler_transform( self.sequence, self._cr_class_path, ctrl, 15))
406 Вызывает self.assertIn('location', result)
407 Вызывает self.assertIn('rotation', result)
408 Вызывает self.assertIn('scale', result)
```

<a id="sym-2109029"></a>

## test_cr_vector2d

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 410 · function

```
test_cr_vector2d(self)
```

AST · строки 410–422

```
411 Операция — """Ensures that Vector2D set/get works on a Vector2D control."""
412 Записывает в ctrl значение self._find_control_of_type('VECTOR2D')
413 Если not ctrl
414   Вызывает self.skipTest('No Vector2D control on this rig')
415 Вызывает SequencerControlRigTools.set_vector2d( self.sequence, self._cr_class_path, ctrl, 5, x=1.0, y=2.0, set_key=True )
419 Записывает в result значение json.loads(SequencerControlRigTools.get_vector2d( self.sequence, self._cr_class_path, ctrl, 5))
421 Вызывает self.assertAlmostEqual(result['x'], 1.0, places=0)
422 Вызывает self.assertAlmostEqual(result['y'], 2.0, places=0)
```

<a id="sym-2109030"></a>

## test_get_controls_info

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 424 · function

```
test_get_controls_info(self)
```

AST · строки 424–436

```
425 Операция — """Ensures that get_controls_info returns typed control information."""
426 Записывает в result значение json.loads(SequencerControlRigTools.get_controls_info( self.sequence, self._cr_class_path))
428 Вызывает self.assertGreater(len(result), 0)
429 Записывает в first значение result[0]
430 Вызывает self.assertIn('name', first)
431 Вызывает self.assertIn('type', first)
433 Записывает в types значение {c['type'] for c in result}
434 Вызывает self.assertIn('EULER_TRANSFORM', types)
435 Вызывает self.assertIn('FLOAT', types)
436 Вызывает self.assertIn('BOOL', types)
```

<a id="sym-2109031"></a>

## test_cr_world_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 442 · function

```
test_cr_world_transform(self)
```

AST · строки 442–449

```
443 Операция — """Ensures that world transform get returns valid JSON."""
444 Записывает в result_str значение SequencerControlRigTools.get_world_transform( self.sequence, self._cr_class_path, self.workhorse_control, 0 )
447 Записывает в result значение json.loads(result_str)
448 Вызывает self.assertIn('location', result)
449 Вызывает self.assertIn('rotation', result)
```

<a id="sym-2109032"></a>

## test_cr_set_world_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 451 · function

```
test_cr_set_world_transform(self)
```

AST · строки 451–466

```
452 Операция — """Ensures that set_world_transform persists values."""
453 Вызывает SequencerControlRigTools.set_world_transform( self.sequence, self._cr_class_path, self.workhorse_control, 20, location_x=100.0, location_y=200.0, location_z=300.0, rotation_pitch=10.0, set_key=True )
458 Записывает в result_str значение SequencerControlRigTools.get_world_transform( self.sequence, self._cr_class_path, self.workhorse_control, 20 )
461 Записывает в result значение json.loads(result_str)
462 Вызывает self.assertIn('location', result)
465 Записывает в loc значение result['location']
466 Вызывает self.assertIsInstance(loc['x'], (int, float))
```

<a id="sym-2109033"></a>

## test_get_actor_transform_at_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 468 · function

```
test_get_actor_transform_at_frame(self)
```

AST · строки 468–476

```
469 Операция — """Ensures that an actor's world transform can be queried at a frame."""
470 Записывает в actor_label значение self.__class__._actor.get_actor_label()
471 Записывает в result_str значение SequencerControlRigTools.get_actor_transform_at_frame( self.sequence, actor_label, 0 )
474 Записывает в result значение json.loads(result_str)
475 Вызывает self.assertIn('location', result)
476 Вызывает self.assertIn('rotation', result)
```

<a id="sym-2109034"></a>

## test_key_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 482 · function

```
test_key_controls(self)
```

AST · строки 482–492

```
483 Операция — """Ensures that key_controls creates keys on the CR section."""
484 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track( self.sequence, self._cr_class_path )
487 Записывает в sections значение track.get_sections()
488 Вызывает self.assertGreater(len(sections), 0)
489 Вызывает SequencerControlRigTools.key_controls(sections[0], [self.workhorse_control])
491 Записывает в channels значение SequencerKeyframingTools.get_channel_names(sections[0])
492 Вызывает self.assertGreater(len(channels), 0)
```

<a id="sym-2109035"></a>

## test_key_controls_at_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 494 · function

```
test_key_controls_at_frames(self)
```

AST · строки 494–503

```
495 Операция — """Ensures that key_controls_at_frames creates keys at specified frames."""
496 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track( self.sequence, self._cr_class_path )
499 Записывает в sections значение track.get_sections()
500 Вызывает self.assertGreater(len(sections), 0)
501 Вызывает SequencerControlRigTools.key_controls_at_frames(sections[0], [self.workhorse_control], [10, 20])
502 Записывает в channels значение SequencerKeyframingTools.get_channel_names(sections[0])
503 Вызывает self.assertGreater(len(channels), 0)
```

<a id="sym-2109036"></a>

## test_set_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 509 · function

```
test_set_space(self)
```

AST · строки 509–519

```
510 Операция — """Ensures that setting a CR space completes and returns a bool."""
511 Записывает в ctrl значение self._require_workhorse_control()
514 Вызывает self._expect_log_error('Can not find Space Channel')
515 Записывает в result значение SequencerControlRigTools.set_space( self.sequence, self._cr_class_path, ctrl, space_type='world', frame=10 )
519 Вызывает self.assertIsInstance(result, bool)
```

<a id="sym-2109037"></a>

## test_delete_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 521 · function

```
test_delete_space(self)
```

AST · строки 521–532

```
522 Операция — """Ensures that deleting a space key returns a bool result."""
523 Записывает в ctrl значение self._require_workhorse_control()
524 Вызывает self._expect_log_error('Can not find Space Channel')
525 Вызывает SequencerControlRigTools.set_space( self.sequence, self._cr_class_path, ctrl, space_type='world', frame=30 )
529 Записывает в result значение SequencerControlRigTools.delete_space( self.sequence, self._cr_class_path, ctrl, frame=30 )
532 Вызывает self.assertIsInstance(result, bool)
```

<a id="sym-2109038"></a>

## test_move_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 534 · function

```
test_move_space(self)
```

AST · строки 534–545

```
535 Операция — """Ensures that a space key can be moved from one frame to another."""
536 Записывает в ctrl значение self._require_workhorse_control()
537 Вызывает self._expect_log_error('Can not find Space Channel')
538 Вызывает SequencerControlRigTools.set_space( self.sequence, self._cr_class_path, ctrl, space_type='world', frame=5 )
542 Записывает в result значение SequencerControlRigTools.move_space( self.sequence, self._cr_class_path, ctrl, 5, 15 )
545 Вызывает self.assertIsInstance(result, bool)
```

<a id="sym-2109039"></a>

## test_bake_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 547 · function

```
test_bake_space(self)
```

AST · строки 547–562

```
548 Операция — """Ensures that bake_space completes and returns a result."""
549 Записывает в ctrl значение self._require_workhorse_control()
550 Вызывает self._expect_log_error('Can not find Space Channel')
551 Вызывает SequencerControlRigTools.set_space( self.sequence, self._cr_class_path, ctrl, space_type='world', frame=0 )
555 Вызывает SequencerControlRigTools.set_space( self.sequence, self._cr_class_path, ctrl, space_type='default_parent', frame=60 )
559 Записывает в result значение SequencerControlRigTools.bake_space( self.sequence, self._cr_class_path, [ctrl], 0, 120 )
562 Вызывает self.assertIsInstance(result, bool)
```

<a id="sym-2109040"></a>

## test_tween_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 568 · function

```
test_tween_control_rig(self)
```

AST · строки 568–582

```
569 Операция — """Ensures that tween_control_rig returns a bool result."""
571 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
574 Защищённый блок — try
575   Записывает в result значение SequencerControlRigTools.tween_control_rig( self.sequence, self._cr_class_path, tween_value=0.5 )
578   Вызывает self.assertIsInstance(result, bool)
579   Обработчик исключения — except Exception: # May fail without keys bracketing the playhead.
581     Операция — pass
582 Вызывает SequencerControlRigTools.clear_selection()
```

<a id="sym-2109041"></a>

## test_blend_values_on_selected

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 584 · function

```
test_blend_values_on_selected(self)
```

AST · строки 584–597

```
585 Операция — """Ensures that blend_values_on_selected returns a bool result."""
586 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
589 Защищённый блок — try
590   Записывает в result значение SequencerControlRigTools.blend_values_on_selected( self.sequence, operation='tween', blend_value=0.5 )
593   Вызывает self.assertIsInstance(result, bool)
594   Обработчик исключения — except Exception: # May fail without active keys; acceptable.
596     Операция — pass
597 Вызывает SequencerControlRigTools.clear_selection()
```

<a id="sym-2109042"></a>

## test_get_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 603 · function

```
test_get_anim_layers(self)
```

AST · строки 603–607

```
604 Операция — """Ensures that get_anim_layers returns valid JSON."""
605 Записывает в result_str значение SequencerControlRigTools.get_anim_layers()
606 Записывает в result значение json.loads(result_str)
607 Вызывает self.assertTrue(hasattr(result, "__len__"))
```

<a id="sym-2109043"></a>

## test_add_layer_from_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 609 · function

```
test_add_layer_from_selection(self)
```

AST · строки 609–621

```
610 Операция — """Ensures that add_layer_from_selection returns a valid layer index."""
611 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
614 Защищённый блок — try
615   Записывает в result значение SequencerControlRigTools.add_layer_from_selection()
616   Вызывает self.assertIsInstance(result, int)
617   Вызывает self.assertGreaterEqual(result, 0)
618   Обработчик исключения — except Exception: # May fail without proper layered mode setup.
620     Операция — pass
621 Вызывает SequencerControlRigTools.clear_selection()
```

<a id="sym-2109044"></a>

## test_delete_anim_layer

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 623 · function

```
test_delete_anim_layer(self)
```

AST · строки 623–631

```
624 Операция — """Ensures that delete_anim_layer returns a bool for invalid index."""
628 Вызывает self._expect_log_error('No Anim Layers on Level Sequence')
629 Записывает в result значение SequencerControlRigTools.delete_anim_layer(999)
630 Вызывает self.assertIsInstance(result, bool)
631 Вызывает self.assertFalse(result)
```

<a id="sym-2109045"></a>

## test_duplicate_anim_layer

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 633 · function

```
test_duplicate_anim_layer(self)
```

AST · строки 633–643

```
634 Операция — """Ensures that duplicate_anim_layer returns an int result."""
635 Вызывает self._expect_log_error('No Anim Layers on Level Sequence')
636 Защищённый блок — try
637   Записывает в result значение SequencerControlRigTools.duplicate_anim_layer(0)
638   Вызывает self.assertIsInstance(result, int)
639   Обработчик исключения — except Exception: # May fail if no layers exist; verify get_anim_layers still works.
641     Записывает в result_str значение SequencerControlRigTools.get_anim_layers()
642     Записывает в result значение json.loads(result_str)
643     Вызывает self.assertTrue(hasattr(result, "__len__"))
```

<a id="sym-2109046"></a>

## test_reorder_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 645 · function

```
test_reorder_anim_layers(self)
```

AST · строки 645–650

```
646 Операция — """Ensures that reorder_anim_layers returns False for invalid indices."""
647 Вызывает self._expect_log_error('No Anim Layers on Level Sequence')
648 Записывает в result значение SequencerControlRigTools.reorder_anim_layers(999, 998)
649 Вызывает self.assertIsInstance(result, bool)
650 Вызывает self.assertFalse(result)
```

<a id="sym-2109047"></a>

## test_merge_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 652 · function

```
test_merge_anim_layers(self)
```

AST · строки 652–662

```
653 Операция — """Ensures that merge_anim_layers returns a bool result."""
654 Вызывает self._expect_log_error('No Anim Layers on Level Sequence')
655 Защищённый блок — try
656   Записывает в result значение SequencerControlRigTools.merge_anim_layers([0, 1])
657   Вызывает self.assertIsInstance(result, bool)
658   Обработчик исключения — except Exception: # May fail without enough layers; verify get_anim_layers still works.
660     Записывает в result_str значение SequencerControlRigTools.get_anim_layers()
661     Записывает в result значение json.loads(result_str)
662     Вызывает self.assertTrue(hasattr(result, "__len__"))
```

<a id="sym-2109048"></a>

## test_select_mirrored_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 668 · function

```
test_select_mirrored_controls(self)
```

AST · строки 668–682

```
669 Операция — """Ensures that select_mirrored_controls changes the selection."""
670 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
673 Защищённый блок — try
674   Вызывает SequencerControlRigTools.select_mirrored_controls()
675   Обработчик исключения — except Exception
676     Операция — pass
678 Записывает в selected значение SequencerControlRigTools.get_selected_controls( self.sequence, self._cr_class_path )
681 Вызывает self.assertTrue(hasattr(selected, '__len__'))
682 Вызывает SequencerControlRigTools.clear_selection()
```

<a id="sym-2109049"></a>

## test_mirror_selected_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 684 · function

```
test_mirror_selected_controls(self)
```

AST · строки 684–698

```
685 Операция — """Ensures that mirror_selected_controls does not crash with selection."""
686 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
689 Защищённый блок — try
690   Вызывает SequencerControlRigTools.mirror_selected_controls()
691   Обработчик исключения — except Exception
692     Операция — pass
694 Записывает в selected значение SequencerControlRigTools.get_selected_controls( self.sequence, self._cr_class_path )
697 Вызывает self.assertTrue(hasattr(selected, '__len__'))
698 Вызывает SequencerControlRigTools.clear_selection()
```

<a id="sym-2109050"></a>

## test_zero_transforms

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 704 · function

```
test_zero_transforms(self)
```

AST · строки 704–716

```
705 Операция — """Ensures that zero_transforms completes with the rig in a valid state."""
706 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
709 Вызывает SequencerControlRigTools.zero_transforms(selection_only=True, include_channels=True)
711 Записывает в controls_str значение SequencerControlRigTools.get_controls_info( self.sequence, self._cr_class_path )
714 Записывает в controls значение json.loads(controls_str)
715 Вызывает self.assertGreater(len(controls), 0)
716 Вызывает SequencerControlRigTools.clear_selection()
```

<a id="sym-2109051"></a>

## test_clear_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 718 · function

```
test_clear_selection(self)
```

AST · строки 718–733

```
719 Операция — """Ensures that clear_selection empties the selection."""
721 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
724 Записывает в selected значение SequencerControlRigTools.get_selected_controls( self.sequence, self._cr_class_path )
727 Вызывает self.assertGreaterEqual(len(selected), 1)
729 Вызывает SequencerControlRigTools.clear_selection()
730 Записывает в selected_after значение SequencerControlRigTools.get_selected_controls( self.sequence, self._cr_class_path )
733 Вызывает self.assertEqual(len(selected_after), 0)
```

<a id="sym-2109052"></a>

## test_frame_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 735 · function

```
test_frame_selection(self)
```

AST · строки 735–749

```
736 Операция — """Ensures that frame_selection works with a selection."""
737 Вызывает SequencerControlRigTools.select_control( self.sequence, self._cr_class_path, self.workhorse_control, True )
740 Защищённый блок — try
741   Вызывает SequencerControlRigTools.frame_selection()
742   Обработчик исключения — except Exception: # May fail in headless mode; verify selection is still intact.
744     Операция — pass
745 Записывает в selected значение SequencerControlRigTools.get_selected_controls( self.sequence, self._cr_class_path )
748 Вызывает self.assertGreaterEqual(len(selected), 0)
749 Вызывает SequencerControlRigTools.clear_selection()
```

<a id="sym-2109053"></a>

## test_hide_all_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 751 · function

```
test_hide_all_controls(self)
```

AST · строки 751–765

```
752 Операция — """Ensures that hide_all_controls masks all controls and show restores them."""
753 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track( self.sequence, self._cr_class_path )
756 Записывает в sections значение track.get_sections()
757 Вызывает self.assertGreater(len(sections), 0)
758 Записывает в section значение sections[0]
759 Вызывает SequencerControlRigTools.hide_all_controls(section)
761 Записывает в channels_hidden значение SequencerKeyframingTools.get_channel_names(section)
762 Вызывает SequencerControlRigTools.show_all_controls(section)
763 Записывает в channels_shown значение SequencerKeyframingTools.get_channel_names(section)
765 Вызывает self.assertGreaterEqual(len(channels_shown), len(channels_hidden))
```

<a id="sym-2109054"></a>

## test_snap_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 767 · function

```
test_snap_control_rig(self)
```

AST · строки 767–776

```
768 Операция — """Ensures that snap_control_rig returns a bool result."""
769 Записывает в actor_label значение self.__class__._actor.get_actor_label()
770 Записывает в result значение SequencerControlRigTools.snap_control_rig( self.sequence, self._cr_class_path, control_names=[self.workhorse_control], target_actor_name=actor_label, start_frame=0, end_frame=30, )
776 Вызывает self.assertIsInstance(result, bool)
```

<a id="sym-2109055"></a>

## test_collapse_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 778 · function

```
test_collapse_anim_layers(self)
```

AST · строки 778–791

```
779 Операция — """Ensures that collapse_anim_layers returns a bool result."""
780 Защищённый блок — try
781   Записывает в result значение SequencerControlRigTools.collapse_anim_layers( self.sequence, self._cr_class_path )
784   Вызывает self.assertIsInstance(result, bool)
785   Обработчик исключения — except Exception: # May fail if there are no layers to collapse; verify rig is still valid.
787     Записывает в controls_str значение SequencerControlRigTools.get_controls_info( self.sequence, self._cr_class_path )
790     Записывает в controls значение json.loads(controls_str)
791     Вызывает self.assertGreater(len(controls), 0)
```

<a id="sym-2109056"></a>

## test_is_fk_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 797 · function

```
test_is_fk_control_rig(self)
```

AST · строки 797–804

```
798 Операция — """Ensures that is_fk_control_rig returns a bool."""
799 Записывает в result значение SequencerControlRigTools.is_fk_control_rig( self.sequence, self._cr_asset_path )
802 Вызывает self.assertIsInstance(result, bool)
804 Вызывает self.assertFalse(result)
```

<a id="sym-2109057"></a>

## _roundtrip_bool

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 818 · function

```
_roundtrip_bool(self, getter, setter)
```

AST · строки 818–831

```
819 Операция — """Toggle a bool setting and verify it round-trips, then restore."""
820 Записывает в original значение getter()
821 Вызывает self.assertIsInstance(original, bool)
822 Защищённый блок — try
823   Вызывает setter(not original)
824   Вызывает self.assertEqual(getter(), not original)
825   Вызывает setter(original)
826   Вызывает self.assertEqual(getter(), original)
827 finally
828   Защищённый блок — try
829     Вызывает setter(original)
830     Обработчик исключения — except Exception
831       Операция — pass
```

<a id="sym-2109058"></a>

## test_animation_mode_gizmo_scale_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 833 · function

```
test_animation_mode_gizmo_scale_roundtrip(self)
```

AST · строки 833–844

```
834 Операция — """Gizmo scale (float) round-trips through set/get."""
835 Записывает в original значение SequencerControlRigTools.get_anim_mode_gizmo_scale()
836 Вызывает self.assertIsInstance(original, float)
837 Защищённый блок — try
838   Вызывает SequencerControlRigTools.set_anim_mode_gizmo_scale(5.0)
839   Вызывает self.assertAlmostEqual( SequencerControlRigTools.get_anim_mode_gizmo_scale(), 5.0, places=2, )
843 finally
844   Вызывает SequencerControlRigTools.set_anim_mode_gizmo_scale(original)
```

<a id="sym-2109059"></a>

## test_animation_mode_display_hierarchy_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 846 · function

```
test_animation_mode_display_hierarchy_roundtrip(self)
```

AST · строки 846–850

```
847 Вызывает self._roundtrip_bool( SequencerControlRigTools.get_anim_mode_hierarchy, SequencerControlRigTools.set_anim_mode_hierarchy, )
```

<a id="sym-2109060"></a>

## test_animation_mode_display_nulls_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 852 · function

```
test_animation_mode_display_nulls_roundtrip(self)
```

AST · строки 852–856

```
853 Вызывает self._roundtrip_bool( SequencerControlRigTools.get_anim_mode_nulls, SequencerControlRigTools.set_anim_mode_nulls, )
```

<a id="sym-2109061"></a>

## test_animation_mode_hide_manipulators_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 858 · function

```
test_animation_mode_hide_manipulators_roundtrip(self)
```

AST · строки 858–862

```
859 Вызывает self._roundtrip_bool( SequencerControlRigTools.get_anim_mode_hide_manips, SequencerControlRigTools.set_anim_mode_hide_manips, )
```

<a id="sym-2109062"></a>

## test_animation_mode_only_select_rig_controls_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 864 · function

```
test_animation_mode_only_select_rig_controls_roundtrip(self)
```

AST · строки 864–868

```
865 Вызывает self._roundtrip_bool( SequencerControlRigTools.get_anim_mode_only_rig_sel, SequencerControlRigTools.set_anim_mode_only_rig_sel, )
```

<a id="sym-2109063"></a>

## test_animation_mode_local_transforms_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_control_rig.py, строка 870 · function

```
test_animation_mode_local_transforms_roundtrip(self)
```

AST · строки 870–874

```
871 Вызывает self._roundtrip_bool( SequencerControlRigTools.get_anim_mode_local_spaces, SequencerControlRigTools.set_anim_mode_local_spaces, )
```

<a id="sym-2109064"></a>

## test_convert_to_spawnable_and_back

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_custom_bindings.py, строка 15 · function

```
test_convert_to_spawnable_and_back(self)
```

AST · строки 15–23

```
16 Операция — """Convert a possessable to spawnable and back to possessable."""
17 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
18 Если not bindings
19   Вызывает self.skipTest('No bindings in sequence')
20 Записывает в spawnable_list значение SequencerCustomBindingTools.convert_to_spawnable(bindings[0])
21 Вызывает self.assertGreater(len(spawnable_list), 0)
22 Записывает в possessable значение SequencerCustomBindingTools.convert_to_possessable(spawnable_list[0])
23 Вызывает self.assertIsNotNone(possessable)
```

<a id="sym-2109065"></a>

## test_get_custom_binding_type_on_possessable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_custom_bindings.py, строка 25 · function

```
test_get_custom_binding_type_on_possessable(self)
```

AST · строки 25–31

```
26 Операция — """Possessable binding should return empty custom binding type."""
27 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
28 Если not bindings
29   Вызывает self.skipTest('No bindings in sequence')
30 Записывает в result значение SequencerCustomBindingTools.get_custom_binding_type(bindings[0])
31 Вызывает self.assertEqual(result, "")
```

<a id="sym-2109066"></a>

## test_get_custom_binding_objects_on_possessable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_custom_bindings.py, строка 33 · function

```
test_get_custom_binding_objects_on_possessable(self)
```

AST · строки 33–39

```
34 Операция — """Possessable binding should return empty custom binding objects list."""
35 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
36 Если not bindings
37   Вызывает self.skipTest('No bindings in sequence')
38 Записывает в result значение SequencerCustomBindingTools.get_custom_binding_objects(bindings[0])
39 Вызывает self.assertEqual(len(result), 0)
```

<a id="sym-2109067"></a>

## test_save_default_spawnable_state

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_custom_bindings.py, строка 41 · function

```
test_save_default_spawnable_state(self)
```

AST · строки 41–51

```
42 Операция — """Save default spawnable state on a spawnable binding."""
43 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
44 Если not bindings
45   Вызывает self.skipTest('No bindings in sequence')
46 Записывает в spawnable_list значение SequencerCustomBindingTools.convert_to_spawnable(bindings[0])
47 Если not spawnable_list
48   Вызывает self.skipTest('Could not create spawnable')
49 Вызывает SequencerCustomBindingTools.save_default_spawnable_state(spawnable_list[0])
51 Вызывает SequencerCustomBindingTools.convert_to_possessable(spawnable_list[0])
```

<a id="sym-2109068"></a>

## test_get_child_possessables

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_custom_bindings.py, строка 57 · function

```
test_get_child_possessables(self)
```

AST · строки 57–66

```
58 Операция — """Get component bindings under a spawnable actor binding."""
60 Записывает в spawnable_list значение SequencerCustomBindingTools.convert_to_spawnable(self.binding)
61 Если not spawnable_list
62   Вызывает self.skipTest('Could not create spawnable')
63 Записывает в children значение SequencerTools.get_child_possessables(spawnable_list[0])
64 Вызывает self.assertTrue(hasattr(children, '__len__'))
66 Вызывает SequencerCustomBindingTools.convert_to_possessable(spawnable_list[0])
```

<a id="sym-2109069"></a>

## setUp

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 22 · function

```
setUp(self)
```

AST · строки 22–75

```
23 Вызывает super().setUp()
25 Записывает в self._stack значение None
26 Записывает в self._test_folder значение None
27 Записывает в self._tempdir значение None
28 Записывает в self._mesh_path значение None
29 Записывает в self.sequence значение None
30 Записывает в self.actor значение None
31 Записывает в self.binding значение None
32 Записывает в self.world значение None
37 Записывает в self._mesh_path значение resolve_mannequin_mesh_path()
38 Если self._mesh_path is None
39   Вызывает self.skipTest( 'No skeletal mesh available from candidates: ' + ', '.join(MANNEQUIN_MESH_CANDIDATES) )
43 Записывает в mesh значение unreal.load_asset(self._mesh_path)
44 Если mesh is None
45   Вызывает self.skipTest(f'Mannequin mesh failed to load at {self._mesh_path}')
47 Записывает в self._stack значение ExitStack()
48 Записывает в self._test_folder значение self._stack.enter_context(create_temp_folder())
49 Записывает в self._tempdir значение self._stack.enter_context( tempfile.TemporaryDirectory(prefix='seq_imp_exp_') )
53 Записывает в self.sequence значение SequencerTools.create_level_sequence( self._test_folder, 'ImportExportTest' )
56 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.open_level_sequence( self.sequence )
59 Вызывает SequencerTools.set_playback_range(self.sequence, 0, 30)
61 Записывает в self.actor значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.SkeletalMeshActor, unreal.Vector(0, 0, 0), unreal.Rotator(0, 0, 0), )
66 Записывает в skel_comp значение self.actor.get_editor_property('skeletal_mesh_component')
67 Вызывает skel_comp.set_skeletal_mesh_asset(mesh)
69 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
72 Записывает в bindings значение subsystem.add_actors([self.actor])
73 Записывает в self.binding значение bindings[0]
75 Записывает в self.world значение unreal.EditorLevelLibrary.get_editor_world()
```

<a id="sym-2109070"></a>

## tearDown

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 77 · function

```
None tearDown(self)
```

AST · строки 77–93

```
78 Защищённый блок — try
79   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.empty_selection()
80   Обработчик исключения — except Exception
81     Операция — pass
82 Защищённый блок — try
83   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.close_level_sequence()
84   Обработчик исключения — except Exception
85     Операция — pass
86 Если self.actor
87   Вызывает self.actor.destroy_actor()
88 Записывает в self.sequence значение None
89 Записывает в self.binding значение None
90 Записывает в self.actor значение None
91 Если self._stack is not None
92   Вызывает self._stack.close()
93 Вызывает super().tearDown()
```

<a id="sym-2109071"></a>

## test_export_fbx_writes_file

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 95 · function

```
test_export_fbx_writes_file(self)
```

AST · строки 95–105

```
96 Операция — """export_fbx should write an FBX file to disk."""
97 Записывает в fbx_path значение os.path.join(self._tempdir, 'export.fbx')
98 Записывает в result значение SequencerImportExportTools.export_fbx( self.world, self.sequence, [self.binding], fbx_path )
101 Вызывает self.assertTrue(result, "export_fbx reported failure")
102 Вызывает self.assertTrue(os.path.exists(fbx_path), "FBX file not created")
103 Вызывает self.assertGreater( os.path.getsize(fbx_path), 0, "FBX file is empty" )
```

<a id="sym-2109072"></a>

## test_import_fbx_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 107 · function

```
test_import_fbx_roundtrip(self)
```

AST · строки 107–122

```
108 Операция — """Exporting and reimporting FBX should succeed."""
109 Записывает в fbx_path значение os.path.join(self._tempdir, 'roundtrip.fbx')
110 Вызывает self.assertTrue( SequencerImportExportTools.export_fbx( self.world, self.sequence, [self.binding], fbx_path ) )
115 Вызывает self.assertTrue(os.path.exists(fbx_path))
117 Записывает в import_settings значение unreal.MovieSceneUserImportFBXSettings()
118 Записывает в result значение SequencerImportExportTools.import_fbx( self.world, self.sequence, [self.binding], import_settings, fbx_path )
122 Вызывает self.assertTrue(result, "import_fbx reported failure")
```

<a id="sym-2109073"></a>

## _make_anim_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 124 · function

```
_make_anim_sequence(self, name)
```

AST · строки 124–139

```
125 Операция — """Create an AnimSequence asset with the mannequin skeleton set up-front."""
128 Записывает в mesh значение unreal.load_asset(self._mesh_path)
129 Записывает в skeleton значение mesh.skeleton
130 Вызывает self.assertIsNotNone(skeleton, 'Mannequin mesh has no skeleton')
131 Записывает в factory значение unreal.AnimSequenceFactory()
132 Вызывает factory.set_editor_property('target_skeleton', skeleton)
133 Записывает в anim_seq значение unreal.AssetToolsHelpers.get_asset_tools().create_asset( asset_name=name, package_path=self._test_folder.rstrip('/'), asset_class=unreal.AnimSequence, factory=factory, )
139 Возвращает anim_seq
```

<a id="sym-2109074"></a>

## test_export_anim_sequence_populates_asset

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 141 · function

```
test_export_anim_sequence_populates_asset(self)
```

AST · строки 141–150

```
142 Операция — """export_anim_sequence should bake animation to an AnimSequence asset."""
143 Записывает в anim_seq значение self._make_anim_sequence('TestExportedAnim')
144 Вызывает self.assertIsNotNone(anim_seq)
146 Записывает в result значение SequencerImportExportTools.export_anim_sequence( self.world, self.sequence, anim_seq, self.binding, create_link=False )
150 Вызывает self.assertTrue(result, "export_anim_sequence reported failure")
```

<a id="sym-2109075"></a>

## test_link_anim_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 152 · function

```
test_link_anim_sequence(self)
```

AST · строки 152–165

```
153 Операция — """link_anim_sequence should complete without error."""
154 Записывает в anim_seq значение self._make_anim_sequence('TestLinkedAnim')
155 Вызывает self.assertIsNotNone(anim_seq)
158 Вызывает SequencerImportExportTools.export_anim_sequence( self.world, self.sequence, anim_seq, self.binding, create_link=False )
163 Вызывает SequencerImportExportTools.link_anim_sequence( self.sequence, anim_seq, self.binding )
```

<a id="sym-2109076"></a>

## test_export_fbx_returns_bool

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 167 · function

```
test_export_fbx_returns_bool(self)
```

AST · строки 167–174

```
168 Операция — """export_fbx should return a truthy result after writing the file."""
169 Записывает в fbx_path значение os.path.join(self._tempdir, 'returntype.fbx')
170 Записывает в result значение SequencerImportExportTools.export_fbx( self.world, self.sequence, [self.binding], fbx_path )
173 Вызывает self.assertIsInstance(result, bool)
174 Вызывает self.assertTrue(result)
```

<a id="sym-2109077"></a>

## test_export_fbx_rejects_empty_path

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 176 · function

```
test_export_fbx_rejects_empty_path(self)
```

AST · строки 176–181

```
177 Операция — """Empty path should produce a failure result (decorator catches ValueError)."""
178 Записывает в result значение SequencerImportExportTools.export_fbx( self.world, self.sequence, [self.binding], "" )
181 Вызывает self.assertFalse(result, "export_fbx should fail on empty path")
```

<a id="sym-2109078"></a>

## test_export_fbx_rejects_none_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 183 · function

```
test_export_fbx_rejects_none_sequence(self)
```

AST · строки 183–189

```
184 Операция — """None sequence should produce a failure result (decorator catches ValueError)."""
185 Записывает в fbx_path значение os.path.join(self._tempdir, 'none.fbx')
186 Записывает в result значение SequencerImportExportTools.export_fbx( self.world, None, [self.binding], fbx_path )
189 Вызывает self.assertFalse(result, "export_fbx should fail on None sequence")
```

<a id="sym-2109079"></a>

## test_link_anim_sequence_rejects_none

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 191 · function

```
test_link_anim_sequence_rejects_none(self)
```

AST · строки 191–198

```
192 Операция — """link_anim_sequence should return False for None inputs."""
193 Записывает в anim_seq значение self._make_anim_sequence('TestLinkNoneBool')
194 Вызывает self.assertIsNotNone(anim_seq)
195 Записывает в result значение SequencerImportExportTools.link_anim_sequence( self.sequence, None, self.binding )
198 Вызывает self.assertFalse(result, "link_anim_sequence should fail with None anim")
```

<a id="sym-2109080"></a>

## test_get_linked_anim_sequences_empty

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 200 · function

```
test_get_linked_anim_sequences_empty(self)
```

AST · строки 200–206

```
201 Операция — """Fresh sequence has no linked AnimSequences."""
202 Записывает в result значение SequencerImportExportTools.get_linked_anim_sequences( self.sequence )
205 Вызывает self.assertTrue(hasattr(result, '__len__'))
206 Вызывает self.assertEqual(len(result), 0)
```

<a id="sym-2109081"></a>

## test_get_linked_anim_sequences_after_link

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 208 · function

```
test_get_linked_anim_sequences_after_link(self)
```

AST · строки 208–220

```
209 Операция — """After export with create_link=True, the sequence reports the link."""
210 Записывает в anim_seq значение self._make_anim_sequence('TestLinkedList')
211 Вызывает self.assertIsNotNone(anim_seq)
212 Вызывает SequencerImportExportTools.export_anim_sequence( self.world, self.sequence, anim_seq, self.binding, create_link=True )
216 Записывает в result значение SequencerImportExportTools.get_linked_anim_sequences( self.sequence )
219 Вызывает self.assertTrue(hasattr(result, '__len__'))
220 Вызывает self.assertGreaterEqual(len(result), 1)
```

<a id="sym-2109082"></a>

## test_get_linked_level_sequence_empty

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_import_export.py, строка 222 · function

```
test_get_linked_level_sequence_empty(self)
```

AST · строки 222–227

```
223 Операция — """AnimSequence without a link returns empty string."""
224 Записывает в anim_seq значение self._make_anim_sequence('TestUnlinked')
225 Записывает в result значение SequencerImportExportTools.get_linked_level_sequence(anim_seq)
226 Вызывает self.assertIsInstance(result, str)
227 Вызывает self.assertEqual(result, "")
```

<a id="sym-2109083"></a>

## test_channel_names

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 15 · function

```
test_channel_names(self)
```

AST · строки 15–19

```
16 Операция — """Ensures that a transform section exposes Location.X among its channels."""
17 Записывает в _, section значение self._make_transform_section()
18 Записывает в names значение SequencerKeyframingTools.get_channel_names(section)
19 Вызывает self.assertIn('Location.X', names)
```

<a id="sym-2109084"></a>

## test_add_get_remove_key

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 21 · function

```
test_add_get_remove_key(self)
```

AST · строки 21–32

```
22 Операция — """Ensures that a key can be added, retrieved, and removed."""
23 Записывает в _, section значение self._make_transform_section()
24 Вызывает SequencerKeyframingTools.add_key_float(section, 'Location.X', 30, 42.0)
25 Записывает в keys_json значение json.loads(SequencerKeyframingTools.get_keys(section, 'Location.X'))
26 Записывает в frames значение [k['frame'] for k in keys_json]
27 Вызывает self.assertIn(30, frames)
28 Записывает в removed значение SequencerKeyframingTools.remove_key_at_frame(section, 'Location.X', 30)
29 Вызывает self.assertTrue(removed)
30 Записывает в keys_after значение json.loads(SequencerKeyframingTools.get_keys(section, 'Location.X'))
31 Записывает в frames_after значение [k['frame'] for k in keys_after]
32 Вызывает self.assertNotIn(30, frames_after)
```

<a id="sym-2109085"></a>

## test_add_key_bool

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 38 · function

```
test_add_key_bool(self)
```

AST · строки 38–49

```
39 Операция — """Ensures that a bool key can be added to a visibility channel."""
40 Записывает в track, section значение self._make_track_and_section()
41 Вызывает SequencerTools.set_section_range(section, 0, 120)
42 Записывает в channels значение SequencerKeyframingTools.get_channel_names(section)
43 Если not channels
44   Вызывает self.skipTest('No channels on visibility section')
45 Записывает в channel_name значение channels[0]
46 Вызывает SequencerKeyframingTools.add_key_bool(section, channel_name, 10, True)
47 Записывает в keys_json значение json.loads(SequencerKeyframingTools.get_keys(section, channel_name))
48 Записывает в frames значение [k['frame'] for k in keys_json]
49 Вызывает self.assertIn(10, frames)
```

<a id="sym-2109086"></a>

## test_add_key_integer

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 51 · function

```
test_add_key_integer(self)
```

AST · строки 51–67

```
52 Операция — """Ensures that an integer key can be added and read back."""
53 Записывает в track, section значение self._make_track_and_section()
54 Вызывает SequencerTools.set_section_range(section, 0, 120)
55 Записывает в channels значение SequencerKeyframingTools.get_channel_names(section)
56 Если not channels
57   Вызывает self.skipTest('No channels on visibility section')
58 Записывает в channel_name значение channels[0]
60 Защищённый блок — try
61   Вызывает SequencerKeyframingTools.add_key_integer(section, channel_name, 20, 1)
62   Записывает в keys_str значение SequencerKeyframingTools.get_keys(section, channel_name)
63   Записывает в keys значение json.loads(keys_str)
64   Вызывает self.assertGreaterEqual(len(keys), 1)
65   Обработчик исключения — except Exception: # Some channel types may not accept integer keys; that is acceptable.
67     Операция — pass
```

<a id="sym-2109087"></a>

## test_add_key_string

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 69 · function

```
test_add_key_string(self)
```

AST · строки 69–85

```
70 Операция — """Ensures that add_key_string handles type mismatch gracefully."""
71 Записывает в track, section значение self._make_track_and_section()
72 Вызывает SequencerTools.set_section_range(section, 0, 120)
73 Записывает в channels значение SequencerKeyframingTools.get_channel_names(section)
74 Если not channels
75   Вызывает self.skipTest('No channels on visibility section')
76 Записывает в channel_name значение channels[0]
78 Записывает в raised значение False
79 Защищённый блок — try
80   Вызывает SequencerKeyframingTools.add_key_string(section, channel_name, 15, 'hello')
81   Обработчик исключения — except Exception
82     Записывает в raised значение True
85 Вызывает self.assertIsInstance(raised, bool)
```

<a id="sym-2109088"></a>

## test_set_default_value

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 87 · function

```
test_set_default_value(self)
```

AST · строки 87–100

```
88 Операция — """Ensures that setting a default value persists."""
89 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneFloatTrack.static_class() )
92 Записывает в section значение SequencerTools.add_section(track)
93 Вызывает SequencerTools.set_section_range(section, 0, 120)
94 Записывает в channels значение SequencerKeyframingTools.get_channel_names(section)
95 Если not channels
96   Вызывает self.skipTest('No channels on float track section')
97 Записывает в channel_name значение channels[0]
98 Вызывает SequencerKeyframingTools.set_default_value(section, channel_name, 42.0)
99 Записывает в result значение SequencerKeyframingTools.get_default_value(section, channel_name)
100 Вызывает self.assertAlmostEqual(result, 42.0, places=1)
```

<a id="sym-2109089"></a>

## test_curve_editor_open_close

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 106 · function

```
test_curve_editor_open_close(self)
```

AST · строки 106–111

```
107 Операция — """Open and close the Curve Editor."""
108 Вызывает SequencerKeyframingTools.open_curve_editor()
109 Вызывает self.assertTrue(SequencerKeyframingTools.is_curve_editor_open())
110 Вызывает SequencerKeyframingTools.close_curve_editor()
111 Вызывает self.assertFalse(SequencerKeyframingTools.is_curve_editor_open())
```

<a id="sym-2109090"></a>

## test_curve_editor_empty_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 113 · function

```
test_curve_editor_empty_selection(self)
```

AST · строки 113–119

```
114 Операция — """Empty selection clears all selected keys in the Curve Editor."""
115 Вызывает SequencerKeyframingTools.open_curve_editor()
116 Вызывает SequencerKeyframingTools.curve_editor_empty_selection()
117 Записывает в channels значение SequencerKeyframingTools.get_selected_key_channels()
118 Вызывает self.assertEqual(len(channels), 0)
119 Вызывает SequencerKeyframingTools.close_curve_editor()
```

<a id="sym-2109091"></a>

## test_bake_channel_keys

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 125 · function

```
test_bake_channel_keys(self)
```

AST · строки 125–140

```
126 Операция — """Bake channel values over a range after adding keys."""
127 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieScene3DTransformTrack.static_class() )
130 Записывает в section значение SequencerTools.add_section(track)
131 Вызывает SequencerTools.set_section_range(section, 0, 120)
132 Вызывает SequencerKeyframingTools.add_key_float(section, 'Location.X', 0, 100.0)
133 Вызывает SequencerKeyframingTools.add_key_float(section, 'Location.X', 60, 200.0)
134 Записывает в result значение SequencerKeyframingTools.bake_channel_keys( section, 'Location.X', 0, 60 )
137 Вызывает self.assertTrue(hasattr(result, '__len__'))
138 Вызывает self.assertGreater(len(result), 0)
140 Вызывает self.assertAlmostEqual(result[0], 100.0, places=0)
```

<a id="sym-2109092"></a>

## test_get_keys_by_index

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_keyframing.py, строка 142 · function

```
test_get_keys_by_index(self)
```

AST · строки 142–159

```
143 Операция — """get_keys_by_index returns specific keys by position."""
144 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieScene3DTransformTrack.static_class() )
147 Записывает в section значение SequencerTools.add_section(track)
148 Вызывает SequencerTools.set_section_range(section, 0, 120)
149 Вызывает SequencerKeyframingTools.add_key_float(section, 'Location.X', 0, 1.0)
150 Вызывает SequencerKeyframingTools.add_key_float(section, 'Location.X', 30, 2.0)
151 Вызывает SequencerKeyframingTools.add_key_float(section, 'Location.X', 60, 3.0)
153 Записывает в raw значение SequencerKeyframingTools.get_keys_by_index( section, 'Location.X', [0, 2] )
156 Записывает в keys значение json.loads(raw)
157 Вызывает self.assertEqual(len(keys), 2)
158 Записывает в frames значение sorted(k['frame'] for k in keys)
159 Вызывает self.assertEqual(frames, [0, 60])
```

<a id="sym-2109093"></a>

## test_outliner_tree

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 15 · function

```
test_outliner_tree(self)
```

AST · строки 15–19

```
16 Операция — """Ensures that the outliner tree contains the actor binding label."""
17 Записывает в tree_json значение SequencerOutlinerTools.get_outliner_tree()
18 Записывает в actor_label значение self.actor.get_actor_label()
19 Вызывает self.assertIn(actor_label, tree_json)
```

<a id="sym-2109094"></a>

## test_get_outliner_selection_and_set

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 25 · function

```
test_get_outliner_selection_and_set(self)
```

AST · строки 25–34

```
26 Операция — """Ensures that outliner selection can be set and read back."""
27 Записывает в root, children, outliner значение self._get_outliner_root_and_children()
28 Если not children
29   Вызывает self.skipTest('No outliner children available')
30 Вызывает SequencerOutlinerTools.set_outliner_selection([children[0]])
31 Записывает в selected значение SequencerOutlinerTools.get_outliner_selection()
32 Вызывает self.assertGreaterEqual(len(selected), 1)
34 Вызывает SequencerOutlinerTools.set_outliner_selection([])
```

<a id="sym-2109095"></a>

## test_get_node_label

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 36 · function

```
test_get_node_label(self)
```

AST · строки 36–43

```
37 Операция — """Ensures that an outliner node has a non-empty label."""
38 Записывает в root, children, _ значение self._get_outliner_root_and_children()
39 Если not children
40   Вызывает self.skipTest('No outliner children available')
41 Записывает в label значение SequencerOutlinerTools.get_node_label(children[0])
42 Вызывает self.assertIsInstance(label, str)
43 Вызывает self.assertTrue(len(label) > 0)
```

<a id="sym-2109096"></a>

## test_set_node_expanded_and_is_expanded

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 45 · function

```
test_set_node_expanded_and_is_expanded(self)
```

AST · строки 45–54

```
46 Операция — """Ensures that outliner nodes can be expanded and collapsed."""
47 Записывает в root, children, _ значение self._get_outliner_root_and_children()
48 Если not children
49   Вызывает self.skipTest('No outliner children available')
50 Записывает в node значение children[0]
51 Вызывает SequencerOutlinerTools.set_node_expanded([node], True)
52 Вызывает self.assertTrue(SequencerOutlinerTools.is_node_expanded(node))
53 Вызывает SequencerOutlinerTools.set_node_expanded([node], False)
54 Вызывает self.assertFalse(SequencerOutlinerTools.is_node_expanded(node))
```

<a id="sym-2109097"></a>

## test_set_node_muted

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 56 · function

```
test_set_node_muted(self)
```

AST · строки 56–66

```
57 Операция — """Ensures that muting a node changes the mute state."""
58 Записывает в root, children, outliner значение self._get_outliner_root_and_children()
59 Если not children
60   Вызывает self.skipTest('No outliner children available')
61 Записывает в node значение children[0]
62 Вызывает SequencerOutlinerTools.set_node_muted([node], True)
63 Записывает в muted значение SequencerOutlinerTools.get_muted_nodes()
64 Вызывает self.assertGreaterEqual(len(muted), 1)
66 Вызывает SequencerOutlinerTools.set_node_muted([node], False)
```

<a id="sym-2109098"></a>

## test_set_node_solo

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 68 · function

```
test_set_node_solo(self)
```

AST · строки 68–78

```
69 Операция — """Ensures that soloing a node changes the solo state."""
70 Записывает в root, children, outliner значение self._get_outliner_root_and_children()
71 Если not children
72   Вызывает self.skipTest('No outliner children available')
73 Записывает в node значение children[0]
74 Вызывает SequencerOutlinerTools.set_node_solo([node], True)
75 Записывает в soloed значение SequencerOutlinerTools.get_soloed_nodes()
76 Вызывает self.assertGreaterEqual(len(soloed), 1)
78 Вызывает SequencerOutlinerTools.set_node_solo([node], False)
```

<a id="sym-2109099"></a>

## test_get_sections_for_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 80 · function

```
test_get_sections_for_nodes(self)
```

AST · строки 80–86

```
81 Операция — """Ensures that get_sections_for_nodes returns a list."""
82 Записывает в root, children, _ значение self._get_outliner_root_and_children()
83 Если not children
84   Вызывает self.skipTest('No outliner children available')
85 Записывает в sections значение SequencerOutlinerTools.get_sections_for_nodes(children)
86 Вызывает self.assertTrue(hasattr(sections, "__len__"))
```

<a id="sym-2109100"></a>

## test_get_outliner_children

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_outliner.py, строка 92 · function

```
test_get_outliner_children(self)
```

AST · строки 92–96

```
93 Операция — """Ensures that outliner children can be retrieved for the root node."""
94 Записывает в root, children, _ значение self._get_outliner_root_and_children()
96 Вызывает self.assertGreaterEqual(len(children), 1)
```

<a id="sym-2109101"></a>

## test_create_level_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 17 · function

```
test_create_level_sequence(self)
```

AST · строки 17–22

```
18 Операция — """Ensures that we can create a LevelSequence asset."""
19 Записывает в seq значение SequencerTools.create_level_sequence( self._test_folder, 'LifecycleSeq' )
22 Вызывает self.assertIsInstance(seq, unreal.LevelSequence)
```

<a id="sym-2109102"></a>

## test_open_close_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 24 · function

```
test_open_close_sequence(self)
```

AST · строки 24–32

```
25 Операция — """Ensures that opening and closing a sequence updates the current sequence."""
26 Записывает в current значение SequencerTools.get_current_sequence()
27 Вызывает self.assertIsNotNone(current)
28 Вызывает SequencerTools.close_sequence()
29 Записывает в closed значение SequencerTools.get_current_sequence()
30 Вызывает self.assertIsNone(closed)
32 Вызывает SequencerTools.open_sequence(self.sequence)
```

<a id="sym-2109103"></a>

## test_get_current_and_focused

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 34 · function

```
test_get_current_and_focused(self)
```

AST · строки 34–39

```
35 Операция — """Ensures that get_current_sequence and get_focused_sequence return the open sequence."""
36 Записывает в current значение SequencerTools.get_current_sequence()
37 Записывает в focused значение SequencerTools.get_focused_sequence()
38 Вызывает self.assertIsNotNone(current)
39 Вызывает self.assertIsNotNone(focused)
```

<a id="sym-2109104"></a>

## test_play_pause

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 42 · function

```
test_play_pause(self)
```

AST · строки 42–47

```
43 Операция — """Ensures that play/pause toggles the playing state."""
44 Вызывает SequencerTools.play()
45 Вызывает self.assertTrue(SequencerTools.is_playing())
46 Вызывает SequencerTools.pause()
47 Вызывает self.assertFalse(SequencerTools.is_playing())
```

<a id="sym-2109105"></a>

## test_playhead_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 49 · function

```
test_playhead_frame(self)
```

AST · строки 49–53

```
50 Операция — """Ensures that the playhead can be set and read back."""
51 Вызывает SequencerTools.set_playhead_frame(60)
52 Записывает в result значение SequencerTools.get_playhead_frame()
53 Вызывает self.assertEqual(result, 60)
```

<a id="sym-2109106"></a>

## test_playback_speed

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 55 · function

```
test_playback_speed(self)
```

AST · строки 55–59

```
56 Операция — """Ensures that playback speed can be set and read back."""
57 Вызывает SequencerTools.set_playback_speed(2.0)
58 Записывает в result значение SequencerTools.get_playback_speed()
59 Вызывает self.assertAlmostEqual(result, 2.0, places=1)
```

<a id="sym-2109107"></a>

## test_display_rate

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 62 · function

```
test_display_rate(self)
```

AST · строки 62–66

```
63 Операция — """Ensures that display rate can be set and read back."""
64 Вызывает SequencerTools.set_display_rate(self.sequence, 24)
65 Записывает в rate значение SequencerTools.get_display_rate(self.sequence)
66 Вызывает self.assertEqual(rate.numerator, 24)
```

<a id="sym-2109108"></a>

## test_playback_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 68 · function

```
test_playback_range(self)
```

AST · строки 68–73

```
69 Операция — """Ensures that playback range can be set and read back."""
70 Вызывает SequencerTools.set_playback_range(self.sequence, 10, 200)
71 Записывает в result значение json.loads(SequencerTools.get_playback_range(self.sequence))
72 Вызывает self.assertEqual(result['start'], 10)
73 Вызывает self.assertEqual(result['end'], 200)
```

<a id="sym-2109109"></a>

## test_marked_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 75 · function

```
test_marked_frames(self)
```

AST · строки 75–80

```
76 Операция — """Ensures that marked frames can be added and retrieved."""
77 Вызывает SequencerTools.add_marked_frame(self.sequence, 50)
78 Записывает в frames значение SequencerTools.get_marked_frames(self.sequence)
79 Записывает в frame_values значение [f.frame_number.value for f in frames]
80 Вызывает self.assertIn(50, frame_values)
```

<a id="sym-2109110"></a>

## test_get_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 83 · function

```
test_get_bindings(self)
```

AST · строки 83–86

```
84 Операция — """Ensures that get_bindings returns at least the actor binding from setUp."""
85 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
86 Вызывает self.assertGreaterEqual(len(bindings), 1)
```

<a id="sym-2109111"></a>

## test_find_binding_by_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 88 · function

```
test_find_binding_by_name(self)
```

AST · строки 88–92

```
89 Операция — """Ensures that we can find a binding by the actor's name."""
90 Записывает в name значение SequencerTools.get_binding_name(self.binding)
91 Записывает в found значение SequencerTools.find_binding_by_name(self.sequence, name)
92 Вызывает self.assertIsNotNone(found)
```

<a id="sym-2109112"></a>

## test_binding_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 94 · function

```
test_binding_name(self)
```

AST · строки 94–98

```
95 Операция — """Ensures that a binding can be renamed and the new name read back."""
96 Вызывает SequencerTools.set_binding_name(self.binding, 'RenamedBinding')
97 Записывает в result значение SequencerTools.get_binding_name(self.binding)
98 Вызывает self.assertEqual(result, 'RenamedBinding')
```

<a id="sym-2109113"></a>

## test_add_track_to_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 101 · function

```
test_add_track_to_binding(self)
```

AST · строки 101–108

```
102 Операция — """Ensures that a visibility track can be added to a binding."""
103 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
106 Вызывает self.assertIsNotNone(track)
107 Записывает в tracks значение SequencerTools.get_tracks_on_binding(self.binding)
108 Вызывает self.assertIn(track, tracks)
```

<a id="sym-2109114"></a>

## test_track_display_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 110 · function

```
test_track_display_name(self)
```

AST · строки 110–117

```
111 Операция — """Ensures that a track display name can be set and read back."""
112 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieScene3DTransformTrack.static_class() )
115 Вызывает SequencerTools.set_track_display_name(track, 'MyTrack')
116 Записывает в result значение SequencerTools.get_track_display_name(track)
117 Вызывает self.assertEqual(result, 'MyTrack')
```

<a id="sym-2109115"></a>

## test_remove_track

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 119 · function

```
test_remove_track(self)
```

AST · строки 119–127

```
120 Операция — """Ensures that a track can be added then removed."""
121 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
124 Записывает в tracks_before значение len(SequencerTools.get_tracks_on_binding(self.binding))
125 Вызывает SequencerTools.remove_track(self.binding, track)
126 Записывает в tracks_after значение len(SequencerTools.get_tracks_on_binding(self.binding))
127 Вызывает self.assertEqual(tracks_after, tracks_before - 1)
```

<a id="sym-2109116"></a>

## test_add_get_remove_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 130 · function

```
test_add_get_remove_section(self)
```

AST · строки 130–137

```
131 Операция — """Ensures that sections can be added, listed, and removed."""
132 Записывает в track, section значение self._make_track_and_section()
133 Записывает в sections значение SequencerTools.get_sections(track)
134 Вызывает self.assertIn(section, sections)
135 Вызывает SequencerTools.remove_section(track, section)
136 Записывает в sections_after значение SequencerTools.get_sections(track)
137 Вызывает self.assertNotIn(section, sections_after)
```

<a id="sym-2109117"></a>

## test_section_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 139 · function

```
test_section_range(self)
```

AST · строки 139–145

```
140 Операция — """Ensures that section range can be set and read back."""
141 Записывает в _, section значение self._make_track_and_section()
142 Вызывает SequencerTools.set_section_range(section, 10, 100)
143 Записывает в result значение json.loads(SequencerTools.get_section_range(section))
144 Вызывает self.assertEqual(result['start'], 10)
145 Вызывает self.assertEqual(result['end'], 100)
```

<a id="sym-2109118"></a>

## test_section_easing

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 147 · function

```
test_section_easing(self)
```

AST · строки 147–154

```
148 Операция — """Ensures that ease-in and ease-out can be set and read back."""
149 Записывает в _, section значение self._make_track_and_section()
150 Вызывает SequencerTools.set_section_range(section, 0, 100)
151 Вызывает SequencerTools.set_section_ease_in(section, 5)
152 Вызывает SequencerTools.set_section_ease_out(section, 10)
153 Вызывает self.assertEqual(SequencerTools.get_section_ease_in(section), 5)
154 Вызывает self.assertEqual(SequencerTools.get_section_ease_out(section), 10)
```

<a id="sym-2109119"></a>

## test_section_blend_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 156 · function

```
test_section_blend_type(self)
```

AST · строки 156–162

```
157 Операция — """Ensures that blend type can be set and read back."""
159 Записывает в _, section значение self._make_transform_section()
160 Вызывает SequencerTools.set_section_blend_type(section, 'Additive')
161 Записывает в result значение SequencerTools.get_section_blend_type(section)
162 Вызывает self.assertIn('ADDITIVE', result.upper())
```

<a id="sym-2109120"></a>

## test_section_completion_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 164 · function

```
test_section_completion_mode(self)
```

AST · строки 164–169

```
165 Операция — """Ensures that completion mode can be set and read back."""
166 Записывает в _, section значение self._make_track_and_section()
167 Вызывает SequencerTools.set_section_completion_mode(section, 'KeepState')
168 Записывает в result значение SequencerTools.get_section_completion_mode(section)
169 Вызывает self.assertIn('KEEP_STATE', result.upper())
```

<a id="sym-2109121"></a>

## test_select_tracks

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 172 · function

```
test_select_tracks(self)
```

AST · строки 172–179

```
173 Операция — """Ensures that tracks can be selected and the selection read back."""
174 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
177 Вызывает SequencerTools.select_tracks([track])
178 Записывает в selected значение SequencerTools.get_selected_tracks()
179 Вызывает self.assertIn(track, selected)
```

<a id="sym-2109122"></a>

## test_select_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 181 · function

```
test_select_bindings(self)
```

AST · строки 181–185

```
182 Операция — """Ensures that bindings can be selected and the selection read back."""
183 Вызывает SequencerTools.select_bindings([self.binding])
184 Записывает в selected значение SequencerTools.get_selected_bindings()
185 Вызывает self.assertGreaterEqual(len(selected), 1)
```

<a id="sym-2109123"></a>

## test_empty_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 187 · function

```
test_empty_selection(self)
```

AST · строки 187–197

```
188 Операция — """Ensures that empty_selection clears all selection."""
189 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
192 Вызывает SequencerTools.select_tracks([track])
193 Вызывает SequencerTools.empty_selection()
194 Записывает в selected_tracks значение SequencerTools.get_selected_tracks()
195 Записывает в selected_bindings значение SequencerTools.get_selected_bindings()
196 Вызывает self.assertEqual(len(selected_tracks), 0)
197 Вызывает self.assertEqual(len(selected_bindings), 0)
```

<a id="sym-2109124"></a>

## test_add_get_remove_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 200 · function

```
test_add_get_remove_folder(self)
```

AST · строки 200–208

```
201 Операция — """Ensures that folders can be added, listed, and removed."""
202 Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'TestFolder')
203 Вызывает self.assertIsNotNone(folder)
204 Записывает в folders значение SequencerTools.get_root_folders(self.sequence)
205 Вызывает self.assertIn(folder, folders)
206 Вызывает SequencerTools.remove_root_folder(self.sequence, folder)
207 Записывает в folders_after значение SequencerTools.get_root_folders(self.sequence)
208 Вызывает self.assertNotIn(folder, folders_after)
```

<a id="sym-2109125"></a>

## test_folder_contents

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 210 · function

```
test_folder_contents(self)
```

AST · строки 210–218

```
211 Операция — """Ensures that a track added to a folder appears in its contents."""
212 Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'ContentsFolder')
213 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
216 Вызывает SequencerTools.add_track_to_folder(folder, track)
217 Записывает в contents значение json.loads(SequencerTools.get_folder_contents(folder))
218 Вызывает self.assertGreaterEqual(contents['track_count'], 1)
```

<a id="sym-2109126"></a>

## test_set_loop_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 221 · function

```
test_set_loop_mode(self)
```

AST · строки 221–226

```
222 Операция — """Ensures that loop mode can be set and read back."""
223 Вызывает SequencerTools.set_loop_mode(True)
224 Вызывает self.assertTrue(SequencerTools.get_loop_mode())
225 Вызывает SequencerTools.set_loop_mode(False)
226 Вызывает self.assertFalse(SequencerTools.get_loop_mode())
```

<a id="sym-2109127"></a>

## test_play_to

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 228 · function

```
test_play_to(self)
```

AST · строки 228–238

```
229 Операция — """Ensures that play_to advances the playhead."""
230 Вызывает SequencerTools.set_playhead_frame(0)
231 Защищённый блок — try
232   Вызывает SequencerTools.play_to(60)
233   Обработчик исключения — except Exception
234     Операция — pass
237 Записывает в pos значение SequencerTools.get_playhead_frame()
238 Вызывает self.assertIsInstance(pos, int)
```

<a id="sym-2109128"></a>

## test_refresh_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 240 · function

```
test_refresh_sequence(self)
```

AST · строки 240–245

```
241 Операция — """Ensures that refreshing the sequence keeps it in a valid state."""
242 Вызывает SequencerTools.refresh_sequence()
244 Записывает в current значение SequencerTools.get_current_sequence()
245 Вызывает self.assertIsNotNone(current)
```

<a id="sym-2109129"></a>

## test_force_evaluate

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 247 · function

```
test_force_evaluate(self)
```

AST · строки 247–251

```
248 Операция — """Ensures that force evaluate completes and sequence remains valid."""
249 Вызывает SequencerTools.force_evaluate()
250 Записывает в current значение SequencerTools.get_current_sequence()
251 Вызывает self.assertIsNotNone(current)
```

<a id="sym-2109130"></a>

## test_set_view_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 254 · function

```
test_set_view_range(self)
```

AST · строки 254–259

```
255 Операция — """Ensures that view range can be set and read back."""
256 Вызывает SequencerTools.set_view_range(self.sequence, 0.5, 3.0)
257 Записывает в result значение json.loads(SequencerTools.get_view_range(self.sequence))
258 Вызывает self.assertAlmostEqual(result['start'], 0.5, places=1)
259 Вызывает self.assertAlmostEqual(result['end'], 3.0, places=1)
```

<a id="sym-2109131"></a>

## test_set_work_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 261 · function

```
test_set_work_range(self)
```

AST · строки 261–266

```
262 Операция — """Ensures that work range can be set and read back."""
263 Вызывает SequencerTools.set_work_range(self.sequence, 1.0, 5.0)
264 Записывает в result значение json.loads(SequencerTools.get_work_range(self.sequence))
265 Вызывает self.assertAlmostEqual(result['start'], 1.0, places=1)
266 Вызывает self.assertAlmostEqual(result['end'], 5.0, places=1)
```

<a id="sym-2109132"></a>

## test_add_actors_by_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 269 · function

```
test_add_actors_by_name(self)
```

AST · строки 269–277

```
270 Операция — """Ensures that actors can be added to the sequence by name."""
272 Записывает в new_actor значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.StaticMeshActor, unreal.Vector(100, 0, 0), unreal.Rotator(0, 0, 0))
274 Вызывает new_actor.set_actor_label('AddByNameTestActor')
275 Вызывает self.addCleanup(new_actor.destroy_actor)
276 Записывает в bindings значение SequencerTools.add_actors_by_name(['AddByNameTestActor'])
277 Вызывает self.assertGreaterEqual(len(list(bindings)), 1)
```

<a id="sym-2109133"></a>

## test_create_camera

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 279 · function

```
test_create_camera(self)
```

AST · строки 279–284

```
280 Операция — """Ensures that create_camera returns a valid binding proxy."""
281 Записывает в binding значение SequencerTools.create_camera(spawnable=True)
282 Вызывает self.assertIsNotNone(binding)
283 Записывает в name значение SequencerTools.get_binding_name(binding)
284 Вызывает self.assertTrue(len(name) > 0)
```

<a id="sym-2109134"></a>

## test_remove_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 286 · function

```
test_remove_binding(self)
```

AST · строки 286–292

```
287 Операция — """Ensures that a spawnable binding can be removed from the sequence."""
288 Записывает в binding значение SequencerTools.create_camera(spawnable=True)
289 Записывает в bindings_before значение len(SequencerTools.get_bindings(self.sequence))
290 Вызывает SequencerTools.remove_binding(binding)
291 Записывает в bindings_after значение len(SequencerTools.get_bindings(self.sequence))
292 Вызывает self.assertEqual(bindings_after, bindings_before - 1)
```

<a id="sym-2109135"></a>

## test_get_bound_objects

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 294 · function

```
test_get_bound_objects(self)
```

AST · строки 294–298

```
295 Операция — """Ensures that get_bound_objects returns objects for a possessable binding."""
296 Записывает в objects значение SequencerTools.get_bound_objects(self.binding)
298 Вызывает self.assertTrue(hasattr(objects, "__len__"))
```

<a id="sym-2109136"></a>

## test_add_spawnable_from_class

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 300 · function

```
test_add_spawnable_from_class(self)
```

AST · строки 300–307

```
301 Операция — """Ensures that a spawnable can be created from a CineCameraActor class."""
302 Записывает в binding значение SequencerTools.add_spawnable_from_class( self.sequence, '/Script/CinematicCamera.CineCameraActor' )
305 Вызывает self.assertIsNotNone(binding)
306 Записывает в name значение SequencerTools.get_binding_name(binding)
307 Вызывает self.assertTrue(len(name) > 0)
```

<a id="sym-2109137"></a>

## test_add_track_to_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 310 · function

```
test_add_track_to_sequence(self)
```

AST · строки 310–315

```
311 Операция — """Ensures that a camera cut track can be added to a sequence."""
312 Записывает в track значение SequencerTools.add_track_to_sequence( self.sequence, unreal.MovieSceneCameraCutTrack.static_class() )
315 Вызывает self.assertIsNotNone(track)
```

<a id="sym-2109138"></a>

## test_get_tracks_on_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 317 · function

```
test_get_tracks_on_sequence(self)
```

AST · строки 317–323

```
318 Операция — """Ensures that sequence-level tracks can be retrieved."""
319 Вызывает SequencerTools.add_track_to_sequence( self.sequence, unreal.MovieSceneCameraCutTrack.static_class() )
322 Записывает в tracks значение SequencerTools.get_tracks_on_sequence(self.sequence)
323 Вызывает self.assertGreaterEqual(len(tracks), 1)
```

<a id="sym-2109139"></a>

## test_find_tracks_by_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 325 · function

```
test_find_tracks_by_type(self)
```

AST · строки 325–333

```
326 Операция — """Ensures that tracks can be found by type on a binding."""
327 Вызывает SequencerTools.add_track_to_binding( self.binding, unreal.MovieScene3DTransformTrack.static_class() )
330 Записывает в found значение SequencerTools.find_tracks_by_type( self.binding, unreal.MovieScene3DTransformTrack.static_class() )
333 Вызывает self.assertGreaterEqual(len(found), 1)
```

<a id="sym-2109140"></a>

## test_get_section_properties

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 336 · function

```
test_get_section_properties(self)
```

AST · строки 336–343

```
337 Операция — """Ensures that get_section_properties returns all expected keys."""
338 Записывает в _, section значение self._make_track_and_section()
339 Вызывает SequencerTools.set_section_range(section, 0, 100)
340 Записывает в props значение json.loads(SequencerTools.get_section_properties(section))
341 Цикл — for key in ('start', 'end', 'ease_in', 'ease_out', 'blend_type', 'completion_mode')
343   Вызывает self.assertIn(key, props)
```

<a id="sym-2109141"></a>

## test_select_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 346 · function

```
test_select_sections(self)
```

AST · строки 346–352

```
347 Операция — """Ensures that select_sections and get_selected_sections do not error."""
348 Записывает в _, section значение self._make_track_and_section()
349 Вызывает SequencerTools.select_sections([section])
350 Записывает в selected значение SequencerTools.get_selected_sections()
351 Вызывает self.assertTrue(hasattr(selected, "__len__"))
352 Вызывает SequencerTools.empty_selection()
```

<a id="sym-2109142"></a>

## test_select_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 354 · function

```
test_select_folders(self)
```

AST · строки 354–360

```
355 Операция — """Ensures that select_folders and get_selected_folders do not error."""
356 Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'SelectFolder')
357 Вызывает SequencerTools.select_folders([folder])
358 Записывает в selected значение SequencerTools.get_selected_folders()
359 Вызывает self.assertTrue(hasattr(selected, "__len__"))
360 Вызывает SequencerTools.empty_selection()
```

<a id="sym-2109143"></a>

## test_get_selected_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 362 · function

```
test_get_selected_sections(self)
```

AST · строки 362–367

```
363 Операция — """Ensures that get_selected_sections returns a list."""
364 Вызывает SequencerTools.empty_selection()
365 Записывает в selected значение SequencerTools.get_selected_sections()
366 Вызывает self.assertTrue(hasattr(selected, "__len__"))
367 Вызывает self.assertEqual(len(selected), 0)
```

<a id="sym-2109144"></a>

## test_get_selected_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 369 · function

```
test_get_selected_folders(self)
```

AST · строки 369–374

```
370 Операция — """Ensures that get_selected_folders returns a list."""
371 Вызывает SequencerTools.empty_selection()
372 Записывает в selected значение SequencerTools.get_selected_folders()
373 Вызывает self.assertTrue(hasattr(selected, "__len__"))
374 Вызывает self.assertEqual(len(selected), 0)
```

<a id="sym-2109145"></a>

## test_set_camera_lock_and_get

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 376 · function

```
test_set_camera_lock_and_get(self)
```

AST · строки 376–381

```
377 Операция — """Ensures that camera lock can be set and read back."""
378 Вызывает SequencerTools.set_camera_lock(True)
379 Вызывает self.assertTrue(SequencerTools.is_camera_cut_locked())
380 Вызывает SequencerTools.set_camera_lock(False)
381 Вызывает self.assertFalse(SequencerTools.is_camera_cut_locked())
```

<a id="sym-2109146"></a>

## test_set_sequence_locked_and_get

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 383 · function

```
test_set_sequence_locked_and_get(self)
```

AST · строки 383–388

```
384 Операция — """Ensures that sequence lock can be set and read back."""
385 Вызывает SequencerTools.set_sequence_locked(True)
386 Вызывает self.assertTrue(SequencerTools.get_sequence_lock_state())
387 Вызывает SequencerTools.set_sequence_locked(False)
388 Вызывает self.assertFalse(SequencerTools.get_sequence_lock_state())
```

<a id="sym-2109147"></a>

## test_set_get_selection_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 390 · function

```
test_set_get_selection_range(self)
```

AST · строки 390–395

```
391 Операция — """Ensures that the selection range can be set and read back."""
392 Вызывает SequencerTools.set_selection_range(10, 50)
393 Записывает в result значение json.loads(SequencerTools.get_selection_range())
394 Вызывает self.assertEqual(result['start'], 10)
395 Вызывает self.assertEqual(result['end'], 50)
```

<a id="sym-2109148"></a>

## test_track_filters

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 397 · function

```
test_track_filters(self)
```

AST · строки 397–408

```
398 Операция — """Ensures that track filter names can be retrieved and toggled."""
399 Записывает в names значение SequencerTools.get_track_filter_names()
400 Вызывает self.assertTrue(hasattr(names, "__len__"))
401 Если not names
402   Вызывает self.skipTest('No track filters available')
403 Записывает в filter_name значение names[0]
405 Вызывает SequencerTools.set_track_filter_active(filter_name, True)
406 Вызывает self.assertTrue(SequencerTools.is_track_filter_active(filter_name))
407 Вызывает SequencerTools.set_track_filter_active(filter_name, False)
408 Вызывает self.assertFalse(SequencerTools.is_track_filter_active(filter_name))
```

<a id="sym-2109149"></a>

## test_remove_root_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 411 · function

```
test_remove_root_folder(self)
```

AST · строки 411–418

```
412 Операция — """Ensures that a root folder can be added and then removed."""
413 Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'RemoveMe')
414 Записывает в folders_before значение SequencerTools.get_root_folders(self.sequence)
415 Вызывает self.assertIn(folder, folders_before)
416 Вызывает SequencerTools.remove_root_folder(self.sequence, folder)
417 Записывает в folders_after значение SequencerTools.get_root_folders(self.sequence)
418 Вызывает self.assertNotIn(folder, folders_after)
```

<a id="sym-2109150"></a>

## test_add_binding_to_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 420 · function

```
test_add_binding_to_folder(self)
```

AST · строки 420–425

```
421 Операция — """Ensures that a binding can be added to a folder."""
422 Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'BindingFolder')
423 Вызывает SequencerTools.add_binding_to_folder(folder, self.binding)
424 Записывает в contents значение json.loads(SequencerTools.get_folder_contents(folder))
425 Вызывает self.assertGreaterEqual(contents['binding_count'], 1)
```

<a id="sym-2109151"></a>

## test_add_track_to_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 427 · function

```
test_add_track_to_folder(self)
```

AST · строки 427–435

```
428 Операция — """Ensures that a track can be added to a folder."""
429 Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'TrackFolder')
430 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
433 Вызывает SequencerTools.add_track_to_folder(folder, track)
434 Записывает в contents значение json.loads(SequencerTools.get_folder_contents(folder))
435 Вызывает self.assertGreaterEqual(contents['track_count'], 1)
```

<a id="sym-2109152"></a>

## test_get_sub_sequence_hierarchy

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 438 · function

```
test_get_sub_sequence_hierarchy(self)
```

AST · строки 438–441

```
439 Операция — """Ensures that get_sub_sequence_hierarchy returns a list."""
440 Записывает в hierarchy значение SequencerTools.get_sub_sequence_hierarchy()
441 Вызывает self.assertTrue(hasattr(hierarchy, "__len__"))
```

<a id="sym-2109153"></a>

## test_get_sequence_lock_state

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 443 · function

```
test_get_sequence_lock_state(self)
```

AST · строки 443–446

```
444 Операция — """Ensures that get_sequence_lock_state returns a bool."""
445 Записывает в result значение SequencerTools.get_sequence_lock_state()
446 Вызывает self.assertIsInstance(result, bool)
```

<a id="sym-2109154"></a>

## test_add_actors

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 449 · function

```
test_add_actors(self)
```

AST · строки 449–470

```
450 Операция — """Ensures that add_actors binds an actor list to the sequence."""
451 Записывает в actor2 значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.SkeletalMeshActor, unreal.Vector(100, 0, 0), unreal.Rotator(0, 0, 0), )
456 Защищённый блок — try
457   Записывает в bindings_before значение SequencerTools.get_bindings(self.sequence)
458   Записывает в bindings значение SequencerTools.add_actors([actor2])
459   Вызывает self.assertGreaterEqual(len(bindings), 1)
460   Записывает в bindings_after значение SequencerTools.get_bindings(self.sequence)
461   Вызывает self.assertGreater(len(bindings_after), len(bindings_before))
462 finally
463   Защищённый блок — try
464     Записывает в editor_actor_sub значение unreal.get_editor_subsystem( unreal.EditorActorSubsystem )
467     Вызывает editor_actor_sub.clear_actor_selection_set()
468     Обработчик исключения — except Exception
469       Операция — pass
470   Вызывает actor2.destroy_actor()
```

<a id="sym-2109155"></a>

## test_add_spawnable_from_instance

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 472 · function

```
test_add_spawnable_from_instance(self)
```

AST · строки 472–477

```
473 Операция — """Ensures that a spawnable can be created from an existing object."""
474 Записывает в binding значение SequencerTools.add_spawnable_from_instance( self.sequence, self.actor )
477 Вызывает self.assertIsNotNone(binding)
```

<a id="sym-2109156"></a>

## test_focus_sub_sequence_and_parent

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 480 · function

```
test_focus_sub_sequence_and_parent(self)
```

AST · строки 480–501

```
481 Операция — """Ensures that sub-sequence focus and parent navigation work."""
482 Записывает в sub_seq значение SequencerTools.create_level_sequence( self._test_folder, 'SubSeq' )
485 Записывает в track значение SequencerTools.add_track_to_sequence( self.sequence, unreal.MovieSceneSubTrack.static_class() )
488 Записывает в sections значение SequencerTools.get_sections(track)
489 Если not sections
490   Записывает в section значение SequencerTools.add_section(track)
491 Иначе
492   Записывает в section значение sections[0]
493 Вызывает section.set_editor_property('sub_sequence', sub_seq)
494 Вызывает SequencerTools.set_section_range(section, 0, 120)
496 Вызывает SequencerTools.focus_sub_sequence(section)
497 Записывает в focused значение SequencerTools.get_focused_sequence()
498 Вызывает self.assertEqual(focused, sub_seq)
499 Вызывает SequencerTools.focus_parent_sequence()
500 Записывает в focused_after значение SequencerTools.get_focused_sequence()
501 Вызывает self.assertEqual(focused_after, self.sequence)
```

<a id="sym-2109157"></a>

## test_remove_invalid_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 504 · function

```
test_remove_invalid_bindings(self)
```

AST · строки 504–512

```
505 Операция — """Remove invalid bindings on a clean binding should be a no-op."""
506 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
507 Если not bindings
508   Вызывает self.skipTest('No bindings in sequence')
509 Записывает в count_before значение len(SequencerTools.get_bindings(self.sequence))
510 Вызывает SequencerTools.remove_invalid_bindings(bindings[0])
511 Записывает в count_after значение len(SequencerTools.get_bindings(self.sequence))
512 Вызывает self.assertEqual(count_before, count_after)
```

<a id="sym-2109158"></a>

## test_fix_actor_references

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 514 · function

```
test_fix_actor_references(self)
```

AST · строки 514–519

```
515 Операция — """Fix actor references should not change valid bindings."""
516 Записывает в count_before значение len(SequencerTools.get_bindings(self.sequence))
517 Вызывает SequencerTools.fix_actor_references()
518 Записывает в count_after значение len(SequencerTools.get_bindings(self.sequence))
519 Вызывает self.assertEqual(count_before, count_after)
```

<a id="sym-2109159"></a>

## test_get_track_filter_names

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 522 · function

```
test_get_track_filter_names(self)
```

AST · строки 522–527

```
523 Операция — """Get track filter names returns a non-empty list of strings."""
524 Записывает в names значение SequencerTools.get_track_filter_names()
525 Вызывает self.assertGreater(len(names), 0)
526 Цикл — for name in names
527   Вызывает self.assertIsInstance(name, str)
```

<a id="sym-2109160"></a>

## test_track_filter_toggle

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 529 · function

```
test_track_filter_toggle(self)
```

AST · строки 529–539

```
530 Операция — """Toggle a track filter on and off and verify state changes."""
531 Записывает в names значение SequencerTools.get_track_filter_names()
532 Если not names
533   Вызывает self.skipTest('No track filters available')
534 Записывает в name значение names[0]
535 Записывает в original значение SequencerTools.is_track_filter_active(name)
536 Вызывает SequencerTools.set_track_filter_active(name, not original)
537 Вызывает self.assertEqual(SequencerTools.is_track_filter_active(name), not original)
538 Вызывает SequencerTools.set_track_filter_active(name, original)
539 Вызывает self.assertEqual(SequencerTools.is_track_filter_active(name), original)
```

<a id="sym-2109161"></a>

## test_sequence_lock_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 542 · function

```
test_sequence_lock_roundtrip(self)
```

AST · строки 542–549

```
543 Операция — """Lock and unlock the sequence and verify state changes."""
544 Записывает в original значение SequencerTools.is_sequence_locked()
545 Вызывает SequencerTools.set_sequence_locked(True)
546 Вызывает self.assertTrue(SequencerTools.is_sequence_locked())
547 Вызывает SequencerTools.set_sequence_locked(False)
548 Вызывает self.assertFalse(SequencerTools.is_sequence_locked())
549 Вызывает SequencerTools.set_sequence_locked(original)
```

<a id="sym-2109162"></a>

## test_bake_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 551 · function

```
test_bake_transform(self)
```

AST · строки 551–557

```
552 Операция — """Bake transform on a binding should succeed."""
553 Записывает в bindings значение SequencerTools.get_bindings(self.sequence)
554 Если not bindings
555   Вызывает self.skipTest('No bindings in sequence')
556 Записывает в result значение SequencerTools.bake_transform(bindings[:1])
557 Вызывает self.assertTrue(result)
```

<a id="sym-2109163"></a>

## test_get_binding_id

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 560 · function

```
test_get_binding_id(self)
```

AST · строки 560–563

```
561 Операция — """Get binding ID and verify it's a valid object."""
562 Записывает в binding_id значение SequencerTools.get_binding_id(self.sequence, self.binding)
563 Вызывает self.assertIsNotNone(binding_id)
```

<a id="sym-2109164"></a>

## test_get_section_to_key

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 565 · function

```
test_get_section_to_key(self)
```

AST · строки 565–579

```
566 Операция — """Get the active keying section from a track with sections."""
567 Записывает в tracks значение SequencerTools.get_tracks_on_binding(self.binding)
568 Если not tracks
569   Вызывает self.skipTest('No tracks on binding')
572 Цикл — for track in tracks
573   Записывает в sections значение SequencerTools.get_sections(track)
574   Если sections
575     Записывает в keying_section значение SequencerTools.get_section_to_key(track)
576     Если keying_section is not None
577       Вызывает self.assertIn(keying_section, sections)
578     Завершает вызов без значения
579 Вызывает self.fail("No track had sections to test get_section_to_key against.")
```

<a id="sym-2109165"></a>

## test_set_property_name_and_path

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 581 · function

```
test_set_property_name_and_path(self)
```

AST · строки 581–590

```
582 Операция — """Configure a float property track with a property path."""
583 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneFloatTrack.static_class() )
586 Вызывает SequencerTools.set_property_name_and_path( track, 'Test Property', 'RelativeScale3D.X' )
589 Записывает в name значение track.get_property_name()
590 Вызывает self.assertEqual(str(name), 'Test Property')
```

<a id="sym-2109166"></a>

## test_set_section_animation

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 592 · function

```
test_set_section_animation(self)
```

AST · строки 592–607

```
593 Операция — """Set animation on a skeletal animation section."""
594 Записывает в anim_path значение ( '/Game/Characters/UEFN_Mannequin/Animations/Idle/' 'M_Neutral_Stand_Idle_Loop' )
598 Записывает в anim значение unreal.load_asset(anim_path)
599 Если not anim
600   Вызывает self.skipTest(f'Animation not found at {anim_path}')
601 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneSkeletalAnimationTrack.static_class() )
605 Записывает в section значение SequencerTools.add_section(track)
606 Вызывает SequencerTools.set_section_animation(section, anim_path)
607 Вызывает self.assertEqual(section.params.animation, anim)
```

<a id="sym-2109167"></a>

## test_pre_roll_frames_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 613 · function

```
test_pre_roll_frames_roundtrip(self)
```

AST · строки 613–619

```
614 Операция — """Pre-roll frames can be set and queried."""
615 Записывает в _, section значение self._make_track_and_section()
616 Вызывает SequencerTools.set_section_pre_roll_frames(section, 8)
617 Вызывает self.assertEqual( SequencerTools.get_section_pre_roll_frames(section), 8 )
```

<a id="sym-2109168"></a>

## test_post_roll_frames_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 621 · function

```
test_post_roll_frames_roundtrip(self)
```

AST · строки 621–627

```
622 Операция — """Post-roll frames can be set and queried."""
623 Записывает в _, section значение self._make_track_and_section()
624 Вызывает SequencerTools.set_section_post_roll_frames(section, 12)
625 Вызывает self.assertEqual( SequencerTools.get_section_post_roll_frames(section), 12 )
```

<a id="sym-2109169"></a>

## test_pre_roll_rejects_negative

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 629 · function

```
test_pre_roll_rejects_negative(self)
```

AST · строки 629–633

```
630 Операция — """Pre-roll rejects negative values (decorator catches ValueError)."""
631 Записывает в _, section значение self._make_track_and_section()
632 Записывает в result значение SequencerTools.set_section_pre_roll_frames(section, -5)
633 Вызывает self.assertFalse(result)
```

<a id="sym-2109170"></a>

## test_post_roll_rejects_negative

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 635 · function

```
test_post_roll_rejects_negative(self)
```

AST · строки 635–639

```
636 Операция — """Post-roll rejects negative values (decorator catches ValueError)."""
637 Записывает в _, section значение self._make_track_and_section()
638 Записывает в result значение SequencerTools.set_section_post_roll_frames(section, -5)
639 Вызывает self.assertFalse(result)
```

<a id="sym-2109171"></a>

## test_tag_binding_roundtrip

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 645 · function

```
test_tag_binding_roundtrip(self)
```

AST · строки 645–653

```
646 Операция — """Tag a binding, query tags, untag, verify removal."""
647 Вызывает SequencerTools.tag_binding(self.binding, 'TestTag')
648 Записывает в tags значение SequencerTools.get_binding_tags(self.binding)
649 Вызывает self.assertIn('TestTag', tags)
651 Вызывает SequencerTools.untag_binding(self.binding, 'TestTag')
652 Записывает в tags_after значение SequencerTools.get_binding_tags(self.binding)
653 Вызывает self.assertNotIn('TestTag', tags_after)
```

<a id="sym-2109172"></a>

## test_get_all_binding_tags

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 655 · function

```
test_get_all_binding_tags(self)
```

AST · строки 655–659

```
656 Операция — """get_all_binding_tags returns registered tags for the sequence."""
657 Вызывает SequencerTools.tag_binding(self.binding, 'AllTagsTest')
658 Записывает в all_tags значение SequencerTools.get_all_binding_tags(self.sequence)
659 Вызывает self.assertIn('AllTagsTest', all_tags)
```

<a id="sym-2109173"></a>

## test_find_binding_by_tag

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 661 · function

```
test_find_binding_by_tag(self)
```

AST · строки 661–665

```
662 Операция — """find_binding_by_tag locates the tagged binding."""
663 Вызывает SequencerTools.tag_binding(self.binding, 'FindMe')
664 Записывает в result значение SequencerTools.find_binding_by_tag(self.sequence, 'FindMe')
665 Вызывает self.assertIsNotNone(result)
```

<a id="sym-2109174"></a>

## test_find_bindings_by_tag_returns_list

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 667 · function

```
test_find_bindings_by_tag_returns_list(self)
```

AST · строки 667–672

```
668 Операция — """find_bindings_by_tag returns all matching bindings."""
669 Вызывает SequencerTools.tag_binding(self.binding, 'ListMe')
670 Записывает в result значение SequencerTools.find_bindings_by_tag(self.sequence, 'ListMe')
671 Вызывает self.assertTrue(hasattr(result, '__len__'))
672 Вызывает self.assertGreater(len(result), 0)
```

<a id="sym-2109175"></a>

## test_remove_binding_tag_cleans_all

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 674 · function

```
test_remove_binding_tag_cleans_all(self)
```

AST · строки 674–683

```
675 Операция — """remove_binding_tag clears the tag from the whole sequence."""
676 Вызывает SequencerTools.tag_binding(self.binding, 'RemoveMe')
677 Вызывает self.assertIn( 'RemoveMe', SequencerTools.get_all_binding_tags(self.sequence) )
680 Вызывает SequencerTools.remove_binding_tag(self.sequence, 'RemoveMe')
681 Вызывает self.assertNotIn( 'RemoveMe', SequencerTools.get_all_binding_tags(self.sequence) )
```

<a id="sym-2109176"></a>

## test_find_binding_by_tag_missing_returns_default_id

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 685 · function

```
test_find_binding_by_tag_missing_returns_default_id(self)
```

AST · строки 685–708

```
686 Операция — """find_binding_by_tag returns an invalid/default id when no match exists."""
689 Вызывает SequencerTools.tag_binding(self.binding, 'ExistsForNegativeTest')
690 Записывает в found значение SequencerTools.find_binding_by_tag( self.sequence, 'ExistsForNegativeTest' )
696 Записывает в missing значение SequencerTools.find_binding_by_tag( self.sequence, 'NeverTaggedAnything' )
699 Записывает в default значение unreal.MovieSceneObjectBindingID()
700 Вызывает self.assertEqual( missing.get_editor_property('Guid').export_text(), default.get_editor_property('Guid').export_text(), )
705 Вызывает self.assertNotEqual( found.get_editor_property('Guid').export_text(), default.get_editor_property('Guid').export_text(), )
```

<a id="sym-2109177"></a>

## test_copy_paste_tracks

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 714 · function

```
test_copy_paste_tracks(self)
```

AST · строки 714–747

```
715 Операция — """Copy a track and paste onto another binding, with and without folder."""
716 Записывает в track1 значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
720 Записывает в actor2 значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.SkeletalMeshActor, unreal.Vector(100, 0, 0), unreal.Rotator(0, 0, 0), )
725 Защищённый блок — try
726   Записывает в bindings2 значение SequencerTools.add_actors([actor2])
727   Записывает в target_binding значение bindings2[0]
729   Записывает в token значение SequencerTools.copy_tracks([track1])
730   Вызывает self.assertIsInstance(token, str)
731   Вызывает self.assertGreater(len(token), 0)
734   Записывает в pasted значение SequencerTools.paste_tracks( token, self.sequence, [target_binding] )
737   Вызывает self.assertGreaterEqual(len(pasted), 1)
741   Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'TrackPasteTarget')
742   Записывает в pasted_in_folder значение SequencerTools.paste_tracks( token, self.sequence, [target_binding], parent_folder=folder )
745   Вызывает self.assertGreaterEqual(len(pasted_in_folder), 1)
746 finally
747   Вызывает actor2.destroy_actor()
```

<a id="sym-2109178"></a>

## test_copy_paste_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 749 · function

```
test_copy_paste_folders(self)
```

AST · строки 749–763

```
750 Операция — """Copy a folder and paste back into the same sequence."""
751 Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'FolderA')
752 Записывает в token значение SequencerTools.copy_folders([folder])
753 Вызывает self.assertIsInstance(token, str)
754 Вызывает self.assertGreater( len(token), 0, 'copy_folders token should be non-empty' )
759 Записывает в pasted значение SequencerTools.paste_folders(token, self.sequence)
760 Вызывает self.assertTrue(hasattr(pasted, '__len__'))
761 Вызывает self.assertGreaterEqual( len(pasted), 1, 'paste_folders should return the new folder' )
```

<a id="sym-2109179"></a>

## test_copy_paste_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 765 · function

```
test_copy_paste_sections(self)
```

AST · строки 765–775

```
766 Операция — """Copy a section and paste onto another track."""
767 Записывает в track1, section1 значение self._make_track_and_section()
769 Записывает в track2 значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
772 Записывает в token значение SequencerTools.copy_sections([section1])
773 Вызывает self.assertIsInstance(token, str)
774 Записывает в pasted значение SequencerTools.paste_sections(token, [track2], 10)
775 Вызывает self.assertTrue(hasattr(pasted, '__len__'))
```

<a id="sym-2109180"></a>

## test_copy_paste_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_sequencer_toolset.py, строка 777 · function

```
test_copy_paste_bindings(self)
```

AST · строки 777–811

```
778 Операция — """Copy a binding and paste back; verify the paste returned it."""
779 Записывает в actor2 значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.SkeletalMeshActor, unreal.Vector(200, 0, 0), unreal.Rotator(0, 0, 0), )
784 Защищённый блок — try
785   Записывает в bindings2 значение SequencerTools.add_actors([actor2])
786   Записывает в source значение bindings2[0]
788   Записывает в token значение SequencerTools.copy_bindings([source])
789   Вызывает self.assertIsInstance(token, str)
790   Вызывает self.assertGreater( len(token), 0, 'copy_bindings token should be non-empty' )
795   Записывает в pasted_root значение SequencerTools.paste_bindings(token, self.sequence)
796   Вызывает self.assertTrue(hasattr(pasted_root, '__len__'))
797   Вызывает self.assertGreaterEqual( len(pasted_root), 1, 'paste_bindings should return the pasted binding' )
804   Записывает в folder значение SequencerTools.add_root_folder(self.sequence, 'PasteTarget')
805   Записывает в pasted_in_folder значение SequencerTools.paste_bindings( token, self.sequence, parent_folder=folder )
808   Вызывает self.assertTrue(hasattr(pasted_in_folder, '__len__'))
809   Вызывает self.assertGreaterEqual(len(pasted_in_folder), 1)
810 finally
811   Вызывает actor2.destroy_actor()
```

<a id="sym-2109181"></a>

## get_section_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 18 · function

```
str get_section_condition(section: unreal.MovieSceneSection)
```

AST · строки 18–33

```
19 Операция — """Get the condition on a section.

    Returns the class path of the condition, or an empty string if
    no condition is set.

    Args:
        section: The section to query.

    Returns:
        Class path of the condition, or empty string.
    """
30 Записывает в condition значение section.get_section_condition()
31 Если condition is None
32   Возвращает ""
33 Возвращает condition.get_class().get_path_name()
```

<a id="sym-2109182"></a>

## set_section_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 37 · function

```
bool set_section_condition( section: unreal.MovieSceneSection, condition_class: str, )
```

AST · строки 37–56

```
41 Операция — """Set a condition on a section.

    Common condition classes:
    - /Script/MovieSceneTracks.MovieScenePlatformCondition
    - /Script/MovieSceneTracks.MovieSceneDirectorBlueprintCondition
    - /Script/MovieScene.MovieSceneGroupCondition

    Args:
        section: The section to modify.
        condition_class: Full class path of the condition type.
    """
52 Записывает в cls значение unreal.load_class(None, condition_class)
53 Если not cls
54   Выбрасывает исключение — raise ValueError(f"Could not load condition class '{condition_class}'.")
55 Вызывает section.set_section_condition(cls)
56 Возвращает True
```

<a id="sym-2109183"></a>

## clear_section_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 60 · function

```
bool clear_section_condition(section: unreal.MovieSceneSection)
```

AST · строки 60–67

```
61 Операция — """Remove the condition from a section.

    Args:
        section: The section to clear the condition from.
    """
66 Вызывает section.clear_section_condition()
67 Возвращает True
```

<a id="sym-2109184"></a>

## get_track_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 71 · function

```
str get_track_condition(track: unreal.MovieSceneTrack)
```

AST · строки 71–83

```
72 Операция — """Get the track-level condition.

    Args:
        track: The track to query.

    Returns:
        Class path of the condition, or empty string.
    """
80 Записывает в condition значение track.get_track_condition()
81 Если condition is None
82   Возвращает ""
83 Возвращает condition.get_class().get_path_name()
```

<a id="sym-2109185"></a>

## set_track_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 87 · function

```
bool set_track_condition( track: unreal.MovieSceneTrack, condition_class: str, )
```

AST · строки 87–101

```
91 Операция — """Set a condition on a track.

    Args:
        track: The track to modify.
        condition_class: Full class path of the condition type.
    """
97 Записывает в cls значение unreal.load_class(None, condition_class)
98 Если not cls
99   Выбрасывает исключение — raise ValueError(f"Could not load condition class '{condition_class}'.")
100 Вызывает track.set_track_condition(cls)
101 Возвращает True
```

<a id="sym-2109186"></a>

## clear_track_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 105 · function

```
bool clear_track_condition(track: unreal.MovieSceneTrack)
```

AST · строки 105–112

```
106 Операция — """Remove the condition from a track.

    Args:
        track: The track to clear the condition from.
    """
111 Вызывает track.clear_track_condition()
112 Возвращает True
```

<a id="sym-2109187"></a>

## get_track_row_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 116 · function

```
str get_track_row_condition(track: unreal.MovieSceneTrack, row_index: int)
```

AST · строки 116–131

```
117 Операция — """Get the condition on a specific track row.

    Args:
        track: The track to query.
        row_index: The row index (0-based).

    Returns:
        Class path of the condition, or empty string.
    """
128 Записывает в condition значение track.get_track_row_condition(row_index)
129 Если condition is None
130   Возвращает ""
131 Возвращает condition.get_class().get_path_name()
```

<a id="sym-2109188"></a>

## set_track_row_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 135 · function

```
bool set_track_row_condition( track: unreal.MovieSceneTrack, row_index: int, condition_class: str, )
```

AST · строки 135–151

```
140 Операция — """Set a condition on a specific track row.

    Args:
        track: The track to modify.
        row_index: The row index (0-based).
        condition_class: Full class path of the condition type.
    """
147 Записывает в cls значение unreal.load_class(None, condition_class)
148 Если not cls
149   Выбрасывает исключение — raise ValueError(f"Could not load condition class '{condition_class}'.")
150 Вызывает track.set_track_row_condition(row_index, cls)
151 Возвращает True
```

<a id="sym-2109189"></a>

## clear_track_row_condition

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/conditions.py, строка 155 · function

```
bool clear_track_row_condition(track: unreal.MovieSceneTrack, row_index: int)
```

AST · строки 155–163

```
156 Операция — """Remove the condition from a specific track row.

    Args:
        track: The track to modify.
        row_index: The row index (0-based).
    """
162 Вызывает track.clear_track_row_condition(row_index)
163 Возвращает True
```

<a id="sym-2109190"></a>

## create

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 51 · function

```
unreal.ControlRigBlueprint create(path: str)
```

AST · строки 51–71

```
52 Операция — """Creates a new Control Rig at the given location.

    Args:
        path: The content browser path for the new Control Rig.

    Returns:
        The newly created ControlRigBlueprint.
    """
60 Записывает в package_path значение "/".join(path.split("/")[:-1])
61 Записывает в asset_name значение path.split("/")[-1]
63 Записывает в control_rig значение create_asset( package_path, asset_name, unreal.ControlRigBlueprint, unreal.ControlRigBlueprintFactory() )
70 Вызывает unreal.EditorAssetLibrary.save_asset(path, only_if_is_dirty=False)
71 Возвращает control_rig
```

<a id="sym-2109191"></a>

## import_bones_from_asset

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 79 · function

```
list[unreal.RigElementKey] import_bones_from_asset( control_rig: unreal.ControlRigBlueprint, skeletal_mesh: unreal.SkeletalMesh )
```

AST · строки 79–102

```
83 Операция — """Import bones from the given skeletal mesh to the Control Rig hierarchy.

    Args:
        control_rig: The Control Rig to import bones into.
        skeletal_mesh: The skeletal mesh to import bones from.

    Returns:
        List of RigElementKeys for the imported bones.
    """
92 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
93 Записывает в controller значение hierarchy.get_controller()
94 Записывает в keys значение controller.import_bones_from_asset( skeletal_mesh.get_path_name(), '', True, True, False )
97 Если not keys
98   Выбрасывает исключение — raise ValueError( f"Failed to import bones from '{skeletal_mesh.get_path_name()}'. " "Ensure the skeletal mesh has a valid skeleton." )
102 Возвращает list(keys)
```

<a id="sym-2109192"></a>

## get_elements

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 106 · function

```
list[unreal.RigElementKey] get_elements( control_rig: unreal.ControlRigBlueprint, element_type: unreal.RigElementType | None = None )
```

AST · строки 106–125

```
110 Операция — """Get hierarchy elements of the specified type.

    Args:
        control_rig: The Control Rig to query.
        element_type: Type of elements to return, or None for all elements.

    Returns:
        List of RigElementKeys matching the specified type.
    """
119 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
120 Записывает в all_keys значение hierarchy.get_all_keys()
122 Если element_type is None
123   Возвращает list(all_keys)
125 Возвращает [key for key in all_keys if key.type == element_type]
```

<a id="sym-2109193"></a>

## get_all_bones

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 129 · function

```
list[unreal.RigElementKey] get_all_bones(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 129–138

```
130 Операция — """Get all bones in the Control Rig hierarchy.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        List of RigElementKeys for all bones.
    """
138 Возвращает ControlRigTools.get_elements(control_rig, unreal.RigElementType.BONE)
```

<a id="sym-2109194"></a>

## get_all_nulls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 142 · function

```
list[unreal.RigElementKey] get_all_nulls(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 142–151

```
143 Операция — """Get all nulls (locators) in the Control Rig hierarchy.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        List of RigElementKeys for all nulls.
    """
151 Возвращает ControlRigTools.get_elements(control_rig, unreal.RigElementType.NULL)
```

<a id="sym-2109195"></a>

## get_all_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 155 · function

```
list[unreal.RigElementKey] get_all_controls(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 155–164

```
156 Операция — """Get all controls in the Control Rig hierarchy.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        List of RigElementKeys for all controls.
    """
164 Возвращает ControlRigTools.get_elements(control_rig, unreal.RigElementType.CONTROL)
```

<a id="sym-2109196"></a>

## add_element

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 168 · function

```
unreal.RigElementKey add_element( control_rig: unreal.ControlRigBlueprint, name: str, element_type: str, parent: unreal.RigElementKey | None = None, transform: unreal.Transform | None = None )
```

AST · строки 168–215

```
175 Операция — """Add a bone or null element to the Control Rig hierarchy.

    Args:
        control_rig: The Control Rig to add the element to.
        name: Name for the new element.
        element_type: Type of element to create: "bone" or "null".
        parent: Parent element in the hierarchy. None creates at root level.
        transform: Initial world transform. Uses identity if None.
            Only specified fields are applied; unset fields use identity.

    Returns:
        The RigElementKey for the newly created element.
    """
188 Записывает в element_type_lower значение element_type.lower()
189 Если element_type_lower not in ("bone", "null")
190   Выбрасывает исключение — raise ValueError( f"add_element only supports 'bone' or 'null' types, got '{element_type}'. " "Use add_control() for controls." )
195 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
196 Записывает в controller значение hierarchy.get_controller()
198 Записывает в parent_key значение parent if parent else unreal.RigElementKey()
199 Записывает в init_transform значение transform or unreal.Transform()
201 Если element_type_lower == "bone"
202   Возвращает controller.add_bone( name, parent_key, init_transform, True, # bTransformInGlobal unreal.RigBoneType.USER )
209 Иначе
210   Возвращает controller.add_null( name, parent_key, init_transform, True # bTransformInGlobal )
```

<a id="sym-2109197"></a>

## add_bone

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 219 · function

```
unreal.RigElementKey add_bone( control_rig: unreal.ControlRigBlueprint, name: str, parent: unreal.RigElementKey | None = None, transform: unreal.Transform | None = None )
```

AST · строки 219–239

```
225 Операция — """Add a bone to the Control Rig hierarchy.

    Args:
        control_rig: The Control Rig to add the bone to.
        name: Name for the new bone.
        parent: Parent element in the hierarchy. None creates at root level.
        transform: Initial world transform. Uses identity if None.
            Only specified fields are applied; unset fields use identity.

    Returns:
        The RigElementKey for the newly created bone.
    """
237 Возвращает ControlRigTools.add_element( control_rig, name, "bone", parent, transform )
```

<a id="sym-2109198"></a>

## add_null

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 243 · function

```
unreal.RigElementKey add_null( control_rig: unreal.ControlRigBlueprint, name: str, parent: unreal.RigElementKey | None = None, transform: unreal.Transform | None = None )
```

AST · строки 243–263

```
249 Операция — """Add a null (locator) to the Control Rig hierarchy.

    Args:
        control_rig: The Control Rig to add the null to.
        name: Name for the new null.
        parent: Parent element in the hierarchy. None creates at root level.
        transform: Initial world transform. Uses identity if None.
            Only specified fields are applied; unset fields use identity.

    Returns:
        The RigElementKey for the newly created null.
    """
261 Возвращает ControlRigTools.add_element( control_rig, name, "null", parent, transform )
```

<a id="sym-2109199"></a>

## add_control

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 267 · function

```
unreal.RigElementKey add_control( control_rig: unreal.ControlRigBlueprint, name: str, parent: unreal.RigElementKey | None = None, settings: unreal.RigControlSettings | None = None )
```

AST · строки 267–297

```
273 Операция — """Add a control to the hierarchy.

    Args:
        control_rig: The Control Rig to add the control to.
        name: Name for the new control.
        parent: Parent element in the hierarchy. None creates at root level.
        settings: Control settings (shape, color, limits). Uses defaults if None.

    Returns:
        The RigElementKey for the newly created control.
    """
284 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
285 Записывает в controller значение hierarchy.get_controller()
287 Записывает в parent_key значение parent if parent else unreal.RigElementKey()
288 Записывает в ctrl_settings значение settings if settings else unreal.RigControlSettings()
289 Записывает в control_value значение unreal.RigControlValue()
291 Возвращает controller.add_control( name, parent_key, ctrl_settings, control_value, True # bSetupUndo )
```

<a id="sym-2109200"></a>

## get_global_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 301 · function

```
unreal.Transform get_global_transform( control_rig: unreal.ControlRigBlueprint, item: unreal.RigElementKey, initial: bool = False )
```

AST · строки 301–317

```
306 Операция — """Get global transform of a hierarchy element.

    Args:
        control_rig: The Control Rig to query.
        item: The element to get the transform for.
        initial: If True, returns the initial (setup) transform.

    Returns:
        The element's global transform with translation, rotation (euler), and scale.
    """
316 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
317 Возвращает hierarchy.get_global_transform(item, initial)
```

<a id="sym-2109201"></a>

## set_global_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 321 · function

```
None set_global_transform( control_rig: unreal.ControlRigBlueprint, item: unreal.RigElementKey, transform: unreal.Transform, initial: bool = False )
```

AST · строки 321–336

```
327 Операция — """Set global transform of a hierarchy element.

    Args:
        control_rig: The Control Rig to modify.
        item: The element to set the transform for.
        transform: The new global transform.
        initial: If True, sets the initial (setup) transform.
    """
335 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
336 Вызывает hierarchy.set_global_transform(item, transform, initial)
```

<a id="sym-2109202"></a>

## get_local_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 340 · function

```
unreal.Transform get_local_transform( control_rig: unreal.ControlRigBlueprint, item: unreal.RigElementKey, initial: bool = False )
```

AST · строки 340–357

```
345 Операция — """Get local transform of a hierarchy element.

    Args:
        control_rig: The Control Rig to query.
        item: The element to get the transform for.
        initial: If True, returns the initial (setup) transform.

    Returns:
        The element's local transform relative to its parent,
        with translation, rotation (euler), and scale.
    """
356 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
357 Возвращает hierarchy.get_local_transform(item, initial)
```

<a id="sym-2109203"></a>

## set_local_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 361 · function

```
None set_local_transform( control_rig: unreal.ControlRigBlueprint, item: unreal.RigElementKey, transform: unreal.Transform, initial: bool = False )
```

AST · строки 361–376

```
367 Операция — """Set local transform of a hierarchy element.

    Args:
        control_rig: The Control Rig to modify.
        item: The element to set the transform for.
        transform: The new local transform.
        initial: If True, sets the initial (setup) transform.
    """
375 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
376 Вызывает hierarchy.set_local_transform(item, transform, initial)
```

<a id="sym-2109204"></a>

## get_parent

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 380 · function

```
unreal.RigElementKey get_parent( control_rig: unreal.ControlRigBlueprint, item: unreal.RigElementKey )
```

AST · строки 380–394

```
384 Операция — """Get the parent of a hierarchy element.

    Args:
        control_rig: The Control Rig to query.
        item: The element to get the parent of.

    Returns:
        The parent's RigElementKey, or an invalid key if item is at root.
    """
393 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
394 Возвращает hierarchy.get_first_parent(item)
```

<a id="sym-2109205"></a>

## get_children

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 398 · function

```
list[unreal.RigElementKey] get_children( control_rig: unreal.ControlRigBlueprint, item: unreal.RigElementKey, recursive: bool = False )
```

AST · строки 398–414

```
403 Операция — """Get children of a hierarchy element.

    Args:
        control_rig: The Control Rig to query.
        item: The element to get children of.
        recursive: If True, returns all descendants recursively.

    Returns:
        List of child RigElementKeys.
    """
413 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
414 Возвращает list(hierarchy.get_children(item, recursive))
```

<a id="sym-2109206"></a>

## get_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 422 · function

```
unreal.RigVMGraph get_graph( control_rig: unreal.ControlRigBlueprint, graph_name: str )
```

AST · строки 422–438

```
426 Операция — """Get a specific graph from the Control Rig by name.

    Args:
        control_rig: The Control Rig to query.
        graph_name: Name of the graph (e.g., "RigVMModel").

    Returns:
        The RigVMGraph object.
    """
435 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
436 Если not controller
437   Выбрасывает исключение — raise ValueError(f"Cannot find graph '{graph_name}' in Control Rig")
438 Возвращает controller.get_graph()
```

<a id="sym-2109207"></a>

## list_graphs

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 442 · function

```
list[unreal.RigVMGraph] list_graphs(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 442–458

```
443 Операция — """List all graphs in the Control Rig.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        List of RigVMGraph objects (excludes function library).
    """
451 Записывает в models значение control_rig.get_all_models()
452 Записывает в graphs значение []
453 Цикл — for model in models
454   Записывает в graph_name значение model.get_name()
455   Если graph_name == _RIGVM_FUNCTION_LIBRARY
456     Переходит к следующей итерации — continue
457   Вызывает graphs.append(model)
458 Возвращает graphs
```

<a id="sym-2109208"></a>

## add_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 462 · function

```
unreal.RigVMGraph add_graph( control_rig: unreal.ControlRigBlueprint, name: str )
```

AST · строки 462–486

```
466 Операция — """Create a new empty graph in the Control Rig.

    Args:
        control_rig: The Control Rig to add the graph to.
        name: Name for the new graph.

    Returns:
        The newly created RigVMGraph.
    """
475 Вызывает control_rig.add_model(name, False, False)
478 Если not name.startswith(_RIGVM_MODEL)
479   Записывает в full_name значение f"{_RIGVM_MODEL} {name}"
480 Иначе
481   Записывает в full_name значение name
483 Записывает в controller значение control_rig.get_controller_by_name(full_name)
484 Если not controller
485   Выбрасывает исключение — raise ValueError(f"Failed to create graph '{name}'")
486 Возвращает controller.get_graph()
```

<a id="sym-2109209"></a>

## get_forward_solve_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 490 · function

```
unreal.RigVMGraph get_forward_solve_graph(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 490–502

```
491 Операция — """Get the forward solve graph (main execution graph).

    This graph contains the BeginExecution event and runs during normal
    animation evaluation.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        The forward solve RigVMGraph.
    """
502 Возвращает ControlRigTools.get_graph(control_rig, _RIGVM_MODEL)
```

<a id="sym-2109210"></a>

## get_event_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 506 · function

```
unreal.RigVMGraph get_event_graph( control_rig: unreal.ControlRigBlueprint, event_type: EventType )
```

AST · строки 506–524

```
510 Операция — """Get a graph containing the specified event type.

    Args:
        control_rig: The Control Rig to query.
        event_type: The event type to search for.

    Returns:
        The RigVMGraph containing the specified event.
    """
519 Записывает в graph_name значение ControlRigTools._find_graph_with_event(control_rig, event_type)
520 Если not graph_name
521   Выбрасывает исключение — raise ValueError( f"No graph found containing '{event_type}' event in Control Rig" )
524 Возвращает ControlRigTools.get_graph(control_rig, graph_name)
```

<a id="sym-2109211"></a>

## get_backward_solve_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 528 · function

```
unreal.RigVMGraph get_backward_solve_graph(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 528–540

```
529 Операция — """Get the backward solve graph.

    The backward solve graph contains the InverseExecution event and runs
    during IK operations.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        The backward solve RigVMGraph.
    """
540 Возвращает ControlRigTools.get_event_graph(control_rig, EventType.BACKWARD_SOLVE)
```

<a id="sym-2109212"></a>

## get_interaction_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 544 · function

```
unreal.RigVMGraph get_interaction_graph(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 544–556

```
545 Операция — """Get the interaction graph.

    The interaction graph contains the InteractionExecution event and runs
    during user interaction with controls.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        The interaction RigVMGraph.
    """
556 Возвращает ControlRigTools.get_event_graph(control_rig, EventType.INTERACTION)
```

<a id="sym-2109213"></a>

## add_event_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 560 · function

```
unreal.RigVMGraph add_event_graph( control_rig: unreal.ControlRigBlueprint, event_type: EventType, name: str | None = None )
```

AST · строки 560–596

```
565 Операция — """Create a new graph with the specified event type.

    Args:
        control_rig: The Control Rig to add the graph to.
        event_type: The event type to add (BACKWARD_SOLVE or INTERACTION).
        name: Optional custom name for the graph.

    Returns:
        The newly created RigVMGraph with the event node.
    """
575 Если event_type == EventType.FORWARD_SOLVE
576   Выбрасывает исключение — raise ValueError( "Cannot create a new ForwardSolve graph. " "Use get_forward_solve_graph() for the main execution graph." )
581 Записывает в default_names значение { EventType.BACKWARD_SOLVE: "Backward Solve", EventType.INTERACTION: "Interaction", }
585 Записывает в graph_name значение name or default_names.get(event_type, str(event_type))
586 Записывает в graph значение ControlRigTools.add_graph(control_rig, graph_name)
589 Вызывает ControlRigTools.add_event_node( control_rig, graph, event_type, unreal.Vector2D(200, 400) )
596 Возвращает graph
```

<a id="sym-2109214"></a>

## add_backward_solve_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 600 · function

```
unreal.RigVMGraph add_backward_solve_graph( control_rig: unreal.ControlRigBlueprint, name: str | None = None )
```

AST · строки 600–613

```
604 Операция — """Create a backward solve graph with InverseExecution event.

    Args:
        control_rig: The Control Rig to add the graph to.
        name: Optional custom name (default: "Backward Solve").

    Returns:
        The newly created RigVMGraph with InverseExecution event.
    """
613 Возвращает ControlRigTools.add_event_graph(control_rig, EventType.BACKWARD_SOLVE, name)
```

<a id="sym-2109215"></a>

## add_interaction_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 617 · function

```
unreal.RigVMGraph add_interaction_graph( control_rig: unreal.ControlRigBlueprint, name: str | None = None )
```

AST · строки 617–630

```
621 Операция — """Create an interaction graph with InteractionExecution event.

    Args:
        control_rig: The Control Rig to add the graph to.
        name: Optional custom name (default: "Interaction").

    Returns:
        The newly created RigVMGraph with InteractionExecution event.
    """
630 Возвращает ControlRigTools.add_event_graph(control_rig, EventType.INTERACTION, name)
```

<a id="sym-2109216"></a>

## create_node

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 638 · function

```
unreal.RigVMNode create_node( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, node_type: str, position: unreal.Vector2D | None = None, node_name: str = "" )
```

AST · строки 638–681

```
645 Операция — """Create a new RigUnit node in the graph.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph to add the node to.
        node_type: RigUnit struct name (e.g., "RigUnit_MathFloatAdd") or
                  full path (e.g., "/Script/ControlRig.RigUnit_MathFloatAdd").
        position: Position in the graph editor. Uses (0, 0) if None.
        node_name: Optional custom name for the node.

    Returns:
        The created RigVMNode.
    """
658 Записывает в graph_name значение graph.get_name()
659 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
660 Если not controller
661   Выбрасывает исключение — raise ValueError(f"Cannot get controller for graph '{graph_name}'")
663 Записывает в pos значение position if position else unreal.Vector2D(0, 0)
666 Если not node_type.startswith('/Script/')
667   Записывает в struct_path значение f"/Script/ControlRig.{node_type}"
668 Иначе
669   Записывает в struct_path значение node_type
671 Записывает в node значение controller.add_unit_node_from_struct_path( struct_path, 'Execute', pos, node_name, False # setup_undo_redo )
679 Если not node
680   Выбрасывает исключение — raise ValueError(f"Failed to create node of type '{node_type}'")
681 Возвращает node
```

<a id="sym-2109217"></a>

## list_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 685 · function

```
list[unreal.RigVMNode] list_nodes( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph )
```

AST · строки 685–698

```
689 Операция — """List all nodes in a graph.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph to query.

    Returns:
        List of RigVMNode objects in the graph.
    """
698 Возвращает list(graph.get_nodes())
```

<a id="sym-2109218"></a>

## delete_node

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 702 · function

```
None delete_node( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, node: unreal.RigVMNode )
```

AST · строки 702–719

```
707 Операция — """Delete a node from the graph.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph containing the node.
        node: The node to delete.
    """
714 Записывает в graph_name значение graph.get_name()
715 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
716 Если not controller
717   Выбрасывает исключение — raise ValueError(f"Cannot get controller for graph '{graph_name}'")
718 Если not controller.remove_node(node, False)
719   Выбрасывает исключение — raise ValueError(f"Failed to delete node '{node.get_name()}'")
```

<a id="sym-2109219"></a>

## get_node_position

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 723 · function

```
unreal.Vector2D get_node_position( control_rig: unreal.ControlRigBlueprint, node: unreal.RigVMNode )
```

AST · строки 723–736

```
727 Операция — """Get the position of a node in the graph editor.

    Args:
        control_rig: The Control Rig containing the node.
        node: The node to query.

    Returns:
        The node's position as Vector2D.
    """
736 Возвращает node.get_position()
```

<a id="sym-2109220"></a>

## set_node_position

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 740 · function

```
None set_node_position( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, node: unreal.RigVMNode, position: unreal.Vector2D )
```

AST · строки 740–759

```
746 Операция — """Set the position of a node in the graph editor.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph containing the node.
        node: The node to move.
        position: The new position.
    """
754 Записывает в graph_name значение graph.get_name()
755 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
756 Если not controller
757   Выбрасывает исключение — raise ValueError(f"Cannot get controller for graph '{graph_name}'")
758 Если not controller.set_node_position(node, position, False, False)
759   Выбрасывает исключение — raise ValueError(f"Failed to set position for node '{node.get_name()}'")
```

<a id="sym-2109221"></a>

## add_event_node

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 763 · function

```
unreal.RigVMNode add_event_node( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, event_type: EventType, position: unreal.Vector2D | None = None )
```

AST · строки 763–782

```
769 Операция — """Add an event node to the graph.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph to add the event to.
        event_type: The type of event node.
        position: Position in the graph. Uses (200, 200) if None.

    Returns:
        The created event RigVMNode.
    """
780 Записывает в pos значение position if position else unreal.Vector2D(200, 200)
781 Записывает в struct_name значение _EVENT_STRUCT_NAMES[event_type]
782 Возвращает ControlRigTools.create_node(control_rig, graph, struct_name, pos)
```

<a id="sym-2109222"></a>

## add_variable_node

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 786 · function

```
unreal.RigVMNode add_variable_node( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, variable_name: str, is_getter: bool = True, position: unreal.Vector2D | None = None )
```

AST · строки 786–837

```
793 Операция — """Create a variable getter or setter node.

    The variable must already exist (created via add_variable first).

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph to add the node to.
        variable_name: Name of the variable to reference.
        is_getter: True for getter node, False for setter node.
        position: Position in the graph. Uses (0, 0) if None.

    Returns:
        The created variable RigVMNode.
    """
807 Записывает в graph_name значение graph.get_name()
808 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
809 Если not controller
810   Выбрасывает исключение — raise ValueError(f"Cannot get controller for graph '{graph_name}'")
812 Записывает в pos значение position if position else unreal.Vector2D(0, 0)
815 Записывает в variable_type значение None
816 Записывает в variables значение control_rig.get_member_variables()
817 Цикл — for var in variables
818   Если var.get_editor_property('name') == variable_name
819     Записывает в variable_type значение var.get_editor_property('cpp_type')
820     Выходит из ближайшего цикла или switch — break
822 Если variable_type is None
823   Выбрасывает исключение — raise ValueError(f"Variable '{variable_name}' not found")
825 Записывает в node значение controller.add_variable_node( variable_name, variable_type, None, # cpp_type object is_getter, '', # default_value pos, '' # node_name )
835 Если not node
836   Выбрасывает исключение — raise ValueError(f"Failed to create variable node for '{variable_name}'")
837 Возвращает node
```

<a id="sym-2109223"></a>

## list_pins

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 845 · function

```
list[unreal.RigVMPin] list_pins( control_rig: unreal.ControlRigBlueprint, node: unreal.RigVMNode )
```

AST · строки 845–858

```
849 Операция — """List all pins on a node.

    Args:
        control_rig: The Control Rig containing the node.
        node: The node to query.

    Returns:
        List of RigVMPin objects on the node.
    """
858 Возвращает list(node.get_pins())
```

<a id="sym-2109224"></a>

## get_pin_value

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 862 · function

```
str get_pin_value( control_rig: unreal.ControlRigBlueprint, pin: unreal.RigVMPin )
```

AST · строки 862–875

```
866 Операция — """Get the default value of a pin.

    Args:
        control_rig: The Control Rig containing the pin.
        pin: The pin to query.

    Returns:
        The pin's default value as a string.
    """
875 Возвращает pin.get_default_value()
```

<a id="sym-2109225"></a>

## set_pin_value

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 879 · function

```
None set_pin_value( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, pin: unreal.RigVMPin, value: str )
```

AST · строки 879–908

```
885 Операция — """Set the default value of a pin.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph containing the pin's node.
        pin: The pin to modify.
        value: The new value as a string. Format depends on pin type:
            - float/double: "1.0"
            - int: "42"
            - bool: "true" or "false"
            - Vector: "(X=1.0,Y=2.0,Z=3.0)"
            - Rotator: "(Pitch=0.0,Yaw=90.0,Roll=0.0)"
            - Transform: "(Rotation=(X=0,Y=0,Z=0,W=1),Translation=(X=0,Y=0,Z=0),Scale3D=(X=1,Y=1,Z=1))"
            - Name/String: "MyValue"
            - Enum: "EnumValue" (without type prefix)
    """
901 Записывает в graph_name значение graph.get_name()
902 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
903 Если not controller
904   Выбрасывает исключение — raise ValueError(f"Cannot get controller for graph '{graph_name}'")
905 Если not controller.set_pin_default_value(pin.get_pin_path(), value, True, False, False)
906   Выбрасывает исключение — raise ValueError( f"Failed to set value '{value}' on pin '{pin.get_pin_path()}'" )
```

<a id="sym-2109226"></a>

## connect_pins

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 912 · function

```
None connect_pins( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, source_pin: unreal.RigVMPin, target_pin: unreal.RigVMPin )
```

AST · строки 912–938

```
918 Операция — """Connect two pins together.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph containing the pins.
        source_pin: The source (output) pin.
        target_pin: The target (input) pin.
    """
926 Записывает в graph_name значение graph.get_name()
927 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
928 Если not controller
929   Выбрасывает исключение — raise ValueError(f"Cannot get controller for graph '{graph_name}'")
930 Если not controller.add_link( source_pin.get_pin_path(), target_pin.get_pin_path(), False # setup_undo_redo )
935   Выбрасывает исключение — raise ValueError( f"Failed to connect '{source_pin.get_pin_path()}' to " f"'{target_pin.get_pin_path()}'" )
```

<a id="sym-2109227"></a>

## disconnect_pins

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 942 · function

```
None disconnect_pins( control_rig: unreal.ControlRigBlueprint, graph: unreal.RigVMGraph, source_pin: unreal.RigVMPin, target_pin: unreal.RigVMPin )
```

AST · строки 942–968

```
948 Операция — """Disconnect two pins.

    Args:
        control_rig: The Control Rig containing the graph.
        graph: The graph containing the pins.
        source_pin: The source (output) pin.
        target_pin: The target (input) pin.
    """
956 Записывает в graph_name значение graph.get_name()
957 Записывает в controller значение control_rig.get_controller_by_name(graph_name)
958 Если not controller
959   Выбрасывает исключение — raise ValueError(f"Cannot get controller for graph '{graph_name}'")
960 Если not controller.break_link( source_pin.get_pin_path(), target_pin.get_pin_path(), False # setup_undo_redo )
965   Выбрасывает исключение — raise ValueError( f"Failed to disconnect '{source_pin.get_pin_path()}' from " f"'{target_pin.get_pin_path()}'" )
```

<a id="sym-2109228"></a>

## get_connected_pins

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 972 · function

```
list[unreal.RigVMPin] get_connected_pins( control_rig: unreal.ControlRigBlueprint, pin: unreal.RigVMPin )
```

AST · строки 972–985

```
976 Операция — """Get all pins connected to this pin.

    Args:
        control_rig: The Control Rig containing the pin.
        pin: The pin to query.

    Returns:
        List of connected RigVMPin objects.
    """
985 Возвращает list(pin.get_linked_source_pins()) + list(pin.get_linked_target_pins())
```

<a id="sym-2109229"></a>

## add_variable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 993 · function

```
None add_variable( control_rig: unreal.ControlRigBlueprint, name: str, type_path: str, is_public: bool = True, is_read_only: bool = False, default_value: str = '' )
```

AST · строки 993–1017

```
1001 Операция — """Add a member variable to the Control Rig.

    Args:
        control_rig: The Control Rig to add the variable to.
        name: Variable name.
        type_path: UE type path (e.g., "double", "float",
                  "/Script/CoreUObject.Vector").
        is_public: Whether the variable is exposed publicly.
        is_read_only: Whether the variable is read-only.
        default_value: Default value as string.
    """
1012 Защищённый блок — try
1013   Вызывает control_rig.add_member_variable( name, type_path, is_public, is_read_only, default_value )
1016   Обработчик исключения — except Exception as e
1017     Выбрасывает исключение — raise RuntimeError(f"Failed to add variable '{name}': {e}") from e
```

<a id="sym-2109230"></a>

## list_variables

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 1021 · function

```
list[unreal.RigVMGraphVariableDescription] list_variables( control_rig: unreal.ControlRigBlueprint )
```

AST · строки 1021–1032

```
1024 Операция — """List all member variables in the Control Rig.

    Args:
        control_rig: The Control Rig to query.

    Returns:
        List of variable descriptions.
    """
1032 Возвращает list(control_rig.get_member_variables())
```

<a id="sym-2109231"></a>

## get_variable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 1036 · function

```
unreal.RigVMGraphVariableDescription get_variable( control_rig: unreal.ControlRigBlueprint, name: str )
```

AST · строки 1036–1053

```
1040 Операция — """Get a specific variable by name.

    Args:
        control_rig: The Control Rig to query.
        name: Variable name.

    Returns:
        The variable description.
    """
1049 Записывает в variables значение control_rig.get_member_variables()
1050 Цикл — for var in variables
1051   Если var.get_editor_property('name') == name
1052     Возвращает var
1053 Выбрасывает исключение — raise ValueError(f"Variable '{name}' not found in Control Rig")
```

<a id="sym-2109232"></a>

## change_variable_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 1057 · function

```
None change_variable_type( control_rig: unreal.ControlRigBlueprint, name: str, new_type: str )
```

AST · строки 1057–1074

```
1062 Операция — """Change the type of an existing variable.

    Args:
        control_rig: The Control Rig containing the variable.
        name: Variable name.
        new_type: New type path (e.g., "double", "float").
    """
1069 Защищённый блок — try
1070   Вызывает control_rig.change_member_variable_type(name, new_type)
1071   Обработчик исключения — except Exception as e
1072     Выбрасывает исключение — raise RuntimeError( f"Failed to change type of variable '{name}' to '{new_type}': {e}" ) from e
```

<a id="sym-2109233"></a>

## remove_variable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 1078 · function

```
None remove_variable( control_rig: unreal.ControlRigBlueprint, name: str )
```

AST · строки 1078–1091

```
1082 Операция — """Remove a member variable from the Control Rig.

    Args:
        control_rig: The Control Rig to modify.
        name: Variable name to remove.
    """
1088 Защищённый блок — try
1089   Вызывает control_rig.remove_member_variable(name)
1090   Обработчик исключения — except Exception as e
1091     Выбрасывает исключение — raise RuntimeError(f"Failed to remove variable '{name}': {e}") from e
```

<a id="sym-2109234"></a>

## _get_hierarchy

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 1098 · function

```
unreal.RigHierarchy _get_hierarchy(control_rig: unreal.ControlRigBlueprint)
```

AST · строки 1098–1102

```
1099 Операция — """Get the RigHierarchy from a Control Rig blueprint."""
1100 Если not control_rig
1101   Выбрасывает исключение — raise ValueError("Control Rig blueprint is None")
1102 Возвращает control_rig.hierarchy
```

<a id="sym-2109235"></a>

## _get_hierarchy_controller

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 1105 · function

```
unreal.RigHierarchyController _get_hierarchy_controller( control_rig: unreal.ControlRigBlueprint )
```

AST · строки 1105–1113

```
1108 Операция — """Get the RigHierarchyController from a Control Rig blueprint."""
1109 Записывает в hierarchy значение ControlRigTools._get_hierarchy(control_rig)
1110 Записывает в controller значение hierarchy.get_controller()
1111 Если not controller
1112   Выбрасывает исключение — raise ValueError("Failed to get hierarchy controller")
1113 Возвращает controller
```

<a id="sym-2109236"></a>

## _find_graph_with_event

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig.py, строка 1116 · function

```
str|None _find_graph_with_event( control_rig: unreal.ControlRigBlueprint, event_type: EventType )
```

AST · строки 1116–1149

```
1120 Операция — """Find graph containing a specific event node."""
1121 Записывает в models значение control_rig.get_all_models()
1122 Если not models
1123   Возвращает None
1125 Записывает в event_struct_name значение _EVENT_STRUCT_NAMES[event_type]
1127 Цикл — for model in models
1128   Записывает в graph_name значение model.get_name()
1130   Если graph_name == _RIGVM_FUNCTION_LIBRARY
1131     Переходит к следующей итерации — continue
1133   Защищённый блок — try
1134     Записывает в controller значение control_rig.get_controller_by_name(graph_name)
1135     Если not controller
1136       Переходит к следующей итерации — continue
1138     Записывает в graph значение controller.get_graph()
1139     Если not graph
1140       Переходит к следующей итерации — continue
1142     Цикл — for node in graph.get_nodes()
1143       Записывает в node_obj значение node.get_script_struct()
1144       Если node_obj and node_obj.get_name() == event_struct_name
1145         Возвращает graph_name
1146     Обработчик исключения — except Exception
1147       Переходит к следующей итерации — continue
1149 Возвращает None
```

<a id="sym-2109237"></a>

## _get_control_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 25 · function

```
_get_control_type(rig, control_name)
```

AST · строки 25–34

```
26 Операция — """Get the ERigControlType for a control on the rig."""
27 Записывает в hierarchy значение rig.get_hierarchy()
28 Записывает в key значение unreal.RigElementKey( type=unreal.RigElementType.CONTROL, name=control_name )
31 Записывает в element значение hierarchy.find_control(key)
32 Если element
33   Возвращает element.settings.control_type
34 Возвращает None
```

<a id="sym-2109238"></a>

## _find_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 37 · function

```
_find_rig(sequence, control_rig_asset_path)
```

AST · строки 37–50

```
38 Операция — """Resolve a UControlRig from the sequence by matching asset path.

    Returns the UControlRig instance or raises ValueError.
    """
42 Если not sequence
43   Выбрасывает исключение — raise ValueError("Sequence is None.")
44 Записывает в proxies значение unreal.ControlRigSequencerLibrary.get_control_rigs(sequence)
45 Цикл — for p in proxies
46   Если control_rig_asset_path in str(p.control_rig.get_class().get_path_name())
47     Возвращает p.control_rig
48 Выбрасывает исключение — raise ValueError( f"Control Rig matching '{control_rig_asset_path}' not found in sequence." )
```

<a id="sym-2109239"></a>

## _find_rig_and_track

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 53 · function

```
_find_rig_and_track(sequence, control_rig_asset_path)
```

AST · строки 53–67

```
54 Операция — """Resolve both UControlRig and its track from the sequence.

    Returns a tuple of (UControlRig, UMovieSceneControlRigParameterTrack)
    or raises ValueError.
    """
59 Если not sequence
60   Выбрасывает исключение — raise ValueError("Sequence is None.")
61 Записывает в proxies значение unreal.ControlRigSequencerLibrary.get_control_rigs(sequence)
62 Цикл — for p in proxies
63   Если control_rig_asset_path in str(p.control_rig.get_class().get_path_name())
64     Возвращает p.control_rig, p.track
65 Выбрасывает исключение — raise ValueError( f"Control Rig matching '{control_rig_asset_path}' not found in sequence." )
```

<a id="sym-2109240"></a>

## get_float

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 73 · function

```
float get_float( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 73–93

```
79 Операция — """Get a float control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the float control.
        frame: The frame number.

    Returns:
        The float value at the given frame.
    """
90 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
91 Возвращает unreal.ControlRigSequencerLibrary.get_local_control_rig_float( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
```

<a id="sym-2109241"></a>

## set_float

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 97 · function

```
bool set_float( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, value: float, set_key: bool = True )
```

AST · строки 97–120

```
105 Операция — """Set a float control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the float control.
        frame: The frame number.
        value: The float value to set.
        set_key: If True, set a keyframe at this frame.
    """
115 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
116 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_float( sequence, rig, control_name, unreal.FrameNumber(value=frame), value, set_key=set_key )
120 Возвращает True
```

<a id="sym-2109242"></a>

## get_bool

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 124 · function

```
bool get_bool( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 124–144

```
130 Операция — """Get a bool control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the bool control.
        frame: The frame number.

    Returns:
        The bool value at the given frame.
    """
141 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
142 Возвращает unreal.ControlRigSequencerLibrary.get_local_control_rig_bool( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
```

<a id="sym-2109243"></a>

## set_bool

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 148 · function

```
bool set_bool( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, value: bool, set_key: bool = True )
```

AST · строки 148–171

```
156 Операция — """Set a bool control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the bool control.
        frame: The frame number.
        value: The bool value to set.
        set_key: If True, set a keyframe at this frame.
    """
166 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
167 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_bool( sequence, rig, control_name, unreal.FrameNumber(value=frame), value, set_key=set_key )
171 Возвращает True
```

<a id="sym-2109244"></a>

## get_int

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 175 · function

```
int get_int( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 175–195

```
181 Операция — """Get an integer control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the integer control.
        frame: The frame number.

    Returns:
        The integer value at the given frame.
    """
192 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
193 Возвращает unreal.ControlRigSequencerLibrary.get_local_control_rig_int( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
```

<a id="sym-2109245"></a>

## set_int

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 199 · function

```
bool set_int( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, value: int, set_key: bool = True )
```

AST · строки 199–222

```
207 Операция — """Set an integer control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the integer control.
        frame: The frame number.
        value: The integer value to set.
        set_key: If True, set a keyframe at this frame.
    """
217 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
218 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_int( sequence, rig, control_name, unreal.FrameNumber(value=frame), value, set_key=set_key )
222 Возвращает True
```

<a id="sym-2109246"></a>

## get_vector2d

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 226 · function

```
str get_vector2d( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 226–248

```
232 Операция — """Get a Vector2D control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the Vector2D control.
        frame: The frame number.

    Returns:
        JSON string with 'x' and 'y' fields.
    """
244 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
245 Записывает в v значение unreal.ControlRigSequencerLibrary.get_local_control_rig_vector2d( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
248 Возвращает json.dumps({"x": v.x, "y": v.y})
```

<a id="sym-2109247"></a>

## set_vector2d

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 252 · function

```
bool set_vector2d( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, x: float = 0.0, y: float = 0.0, set_key: bool = True )
```

AST · строки 252–277

```
261 Операция — """Set a Vector2D control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the Vector2D control.
        frame: The frame number.
        x: X component.
        y: Y component.
        set_key: If True, set a keyframe at this frame.
    """
272 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
273 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_vector2d( sequence, rig, control_name, unreal.FrameNumber(value=frame), unreal.Vector2D(x, y), set_key=set_key )
277 Возвращает True
```

<a id="sym-2109248"></a>

## get_position

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 281 · function

```
str get_position( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 281–303

```
287 Операция — """Get a position control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the position control.
        frame: The frame number.

    Returns:
        JSON string with 'x', 'y', 'z' fields.
    """
299 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
300 Записывает в v значение unreal.ControlRigSequencerLibrary.get_local_control_rig_position( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
303 Возвращает json.dumps({"x": v.x, "y": v.y, "z": v.z})
```

<a id="sym-2109249"></a>

## set_position

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 307 · function

```
bool set_position( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, x: float = 0.0, y: float = 0.0, z: float = 0.0, set_key: bool = True )
```

AST · строки 307–334

```
317 Операция — """Set a position control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the position control.
        frame: The frame number.
        x: X component.
        y: Y component.
        z: Z component.
        set_key: If True, set a keyframe at this frame.
    """
329 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
330 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_position( sequence, rig, control_name, unreal.FrameNumber(value=frame), unreal.Vector(x, y, z), set_key=set_key )
334 Возвращает True
```

<a id="sym-2109250"></a>

## get_rotator

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 338 · function

```
str get_rotator( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 338–360

```
344 Операция — """Get a rotator control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the rotator control.
        frame: The frame number.

    Returns:
        JSON string with 'pitch', 'yaw', 'roll' fields.
    """
356 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
357 Записывает в r значение unreal.ControlRigSequencerLibrary.get_local_control_rig_rotator( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
360 Возвращает json.dumps({"pitch": r.pitch, "yaw": r.yaw, "roll": r.roll})
```

<a id="sym-2109251"></a>

## set_rotator

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 364 · function

```
bool set_rotator( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, pitch: float = 0.0, yaw: float = 0.0, roll: float = 0.0, set_key: bool = True )
```

AST · строки 364–391

```
374 Операция — """Set a rotator control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the rotator control.
        frame: The frame number.
        pitch: Pitch in degrees.
        yaw: Yaw in degrees.
        roll: Roll in degrees.
        set_key: If True, set a keyframe at this frame.
    """
386 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
387 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_rotator( sequence, rig, control_name, unreal.FrameNumber(value=frame), unreal.Rotator(pitch=pitch, yaw=yaw, roll=roll), set_key=set_key )
391 Возвращает True
```

<a id="sym-2109252"></a>

## get_scale

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 395 · function

```
str get_scale( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 395–417

```
401 Операция — """Get a scale control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the scale control.
        frame: The frame number.

    Returns:
        JSON string with 'x', 'y', 'z' fields.
    """
413 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
414 Записывает в v значение unreal.ControlRigSequencerLibrary.get_local_control_rig_scale( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
417 Возвращает json.dumps({"x": v.x, "y": v.y, "z": v.z})
```

<a id="sym-2109253"></a>

## set_scale

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 421 · function

```
bool set_scale( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, x: float = 1.0, y: float = 1.0, z: float = 1.0, set_key: bool = True )
```

AST · строки 421–448

```
431 Операция — """Set a scale control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the scale control.
        frame: The frame number.
        x: X scale.
        y: Y scale.
        z: Z scale.
        set_key: If True, set a keyframe at this frame.
    """
443 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
444 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_scale( sequence, rig, control_name, unreal.FrameNumber(value=frame), unreal.Vector(x, y, z), set_key=set_key )
448 Возвращает True
```

<a id="sym-2109254"></a>

## get_euler_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 452 · function

```
str get_euler_transform( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 452–482

```
458 Операция — """Get an EulerTransform control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the EulerTransform control.
        frame: The frame number.

    Returns:
        JSON string with 'location' (x,y,z), 'rotation' (pitch,yaw,roll),
        and 'scale' (x,y,z) dicts.
    """
471 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
472 Записывает в et значение unreal.ControlRigSequencerLibrary.get_local_control_rig_euler_transform( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
475 Записывает в loc значение et.location
476 Записывает в rot значение et.rotation
477 Записывает в scl значение et.scale
478 Возвращает json.dumps({ "location": {"x": loc.x, "y": loc.y, "z": loc.z}, "rotation": {"pitch": rot.pitch, "yaw": rot.yaw, "roll": rot.roll}, "scale": {"x": scl.x, "y": scl.y, "z": scl.z}, })
```

<a id="sym-2109255"></a>

## set_euler_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 486 · function

```
bool set_euler_transform( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, location_x: float = 0.0, location_y: float = 0.0, location_z: float = 0.0, rotation_pitch: float = 0.0, rotation_yaw: float = 0.0, rotation_roll: float = 0.0, scale_x: float = 1.0, scale_y: float = 1.0, scale_z: float = 1.0, set_key: bool = True )
```

AST · строки 486–523

```
496 Операция — """Set an EulerTransform control value at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the EulerTransform control.
        frame: The frame number.
        location_x: X location.
        location_y: Y location.
        location_z: Z location.
        rotation_pitch: Pitch in degrees.
        rotation_yaw: Yaw in degrees.
        rotation_roll: Roll in degrees.
        scale_x: X scale.
        scale_y: Y scale.
        scale_z: Z scale.
        set_key: If True, set a keyframe at this frame.
    """
514 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
515 Записывает в et значение unreal.EulerTransform()
516 Записывает в et.location значение unreal.Vector(location_x, location_y, location_z)
517 Записывает в et.rotation значение unreal.Rotator(pitch=rotation_pitch, yaw=rotation_yaw, roll=rotation_roll)
518 Записывает в et.scale значение unreal.Vector(scale_x, scale_y, scale_z)
519 Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_euler_transform( sequence, rig, control_name, unreal.FrameNumber(value=frame), et, set_key=set_key )
523 Возвращает True
```

<a id="sym-2109256"></a>

## get_world_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 529 · function

```
str get_world_transform( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 529–555

```
535 Операция — """Get a control's world-space transform at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the control.
        frame: The frame number.

    Returns:
        JSON string with 'location' (x,y,z) and 'rotation' (pitch,yaw,roll).
    """
547 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
548 Записывает в t значение unreal.ControlRigSequencerLibrary.get_control_rig_world_transform( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
551 Записывает в rot значение t.rotation.rotator()
552 Возвращает json.dumps({ "location": {"x": t.translation.x, "y": t.translation.y, "z": t.translation.z}, "rotation": {"pitch": rot.pitch, "yaw": rot.yaw, "roll": rot.roll}, })
```

<a id="sym-2109257"></a>

## set_world_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 559 · function

```
bool set_world_transform( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, location_x: float = 0.0, location_y: float = 0.0, location_z: float = 0.0, rotation_pitch: float = 0.0, rotation_yaw: float = 0.0, rotation_roll: float = 0.0, set_key: bool = True )
```

AST · строки 559–593

```
568 Операция — """Set a control's world-space transform at a specific frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the control.
        frame: The frame number.
        location_x: World X location.
        location_y: World Y location.
        location_z: World Z location.
        rotation_pitch: Pitch in degrees.
        rotation_yaw: Yaw in degrees.
        rotation_roll: Roll in degrees.
        set_key: If True, set a keyframe at this frame.
    """
583 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
584 Записывает в transform значение unreal.Transform( location=[location_x, location_y, location_z], rotation=[rotation_pitch, rotation_yaw, rotation_roll], scale=[1.0, 1.0, 1.0] )
589 Вызывает unreal.ControlRigSequencerLibrary.set_control_rig_world_transform( sequence, rig, control_name, unreal.FrameNumber(value=frame), transform, set_key=set_key )
593 Возвращает True
```

<a id="sym-2109258"></a>

## get_actor_transform_at_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 597 · function

```
str get_actor_transform_at_frame( sequence: unreal.LevelSequence, actor_name: str, frame: int )
```

AST · строки 597–634

```
602 Операция — """Get an actor's world transform at a specific frame.

    Finds the actor by name in the current editor world.

    Args:
        sequence: The LevelSequence.
        actor_name: The name or label of the actor in the level.
        frame: The frame number.

    Returns:
        JSON string with 'location' (x,y,z) and 'rotation' (pitch,yaw,roll).
    """
615 Если not sequence
616   Выбрасывает исключение — raise ValueError("Sequence is None.")
617 Записывает в editor_system значение unreal.get_editor_subsystem(unreal.UnrealEditorSubsystem)
618 Записывает в world значение editor_system.get_editor_world()
619 Записывает в actors значение unreal.GameplayStatics.get_all_actors_of_class(world, unreal.Actor)
620 Записывает в actor значение None
621 Цикл — for a in actors
622   Если actor_name in a.get_actor_label() or actor_name in a.get_name()
623     Записывает в actor значение a
624     Выходит из ближайшего цикла или switch — break
625 Если not actor
626   Выбрасывает исключение — raise ValueError(f"Actor '{actor_name}' not found in level.")
627 Записывает в t значение unreal.ControlRigSequencerLibrary.get_actor_world_transform( sequence, actor, unreal.FrameNumber(value=frame) )
630 Записывает в rot значение t.rotation.rotator()
631 Возвращает json.dumps({ "location": {"x": t.translation.x, "y": t.translation.y, "z": t.translation.z}, "rotation": {"pitch": rot.pitch, "yaw": rot.yaw, "roll": rot.roll}, })
```

<a id="sym-2109259"></a>

## key_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 640 · function

```
bool key_controls( section: unreal.MovieSceneSection, control_names: list[str] )
```

AST · строки 640–657

```
644 Операция — """Key the specified controls on the section at the current Sequencer time.

    Args:
        section: The Control Rig parameter section.
        control_names: List of control names to key.
    """
650 Если not section
651   Выбрасывает исключение — raise ValueError("Section is None.")
652 Если not control_names
653   Выбрасывает исключение — raise ValueError("control_names is empty.")
654 Вызывает unreal.ControlRigSequencerLibrary.key_controls( section, control_names )
657 Возвращает True
```

<a id="sym-2109260"></a>

## key_controls_at_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 661 · function

```
bool key_controls_at_frames( section: unreal.MovieSceneSection, control_names: list[str], frames: list[int] )
```

AST · строки 661–683

```
666 Операция — """Key the specified controls at specific frame numbers.

    Args:
        section: The Control Rig parameter section.
        control_names: List of control names to key.
        frames: List of frame numbers at which to set keys.
    """
673 Если not section
674   Выбрасывает исключение — raise ValueError("Section is None.")
675 Если not control_names
676   Выбрасывает исключение — raise ValueError("control_names is empty.")
677 Если not frames
678   Выбрасывает исключение — raise ValueError("frames is empty.")
679 Записывает в frame_nums значение [unreal.FrameNumber(value=f) for f in frames]
680 Вызывает unreal.ControlRigSequencerLibrary.key_controls_at_frames( section, control_names, frame_nums )
683 Возвращает True
```

<a id="sym-2109261"></a>

## bake_to_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 689 · function

```
bool bake_to_control_rig( sequence: unreal.LevelSequence, binding: unreal.SequencerBindingProxy, control_rig_asset_path: str, reduce_keys: bool = False, tolerance: float = 0.001, reset_controls: bool = True )
```

AST · строки 689–725

```
697 Операция — """Bake existing animation on a binding into a Control Rig track.

    Args:
        sequence: The LevelSequence.
        binding: The skeletal mesh binding to bake from.
        control_rig_asset_path: Path to the CR asset to bake into.
        reduce_keys: If True, perform key reduction after baking.
        tolerance: Key reduction tolerance. Smaller values keep more keys.
        reset_controls: If True, reset all controls to initial value per frame.

    Returns:
        True if baking succeeded.
    """
710 Если not sequence
711   Выбрасывает исключение — raise ValueError("Sequence is None.")
712 Записывает в rig_asset значение unreal.load_asset(control_rig_asset_path)
713 Если not rig_asset
714   Выбрасывает исключение — raise ValueError(f"Could not load CR asset '{control_rig_asset_path}'.")
715 Записывает в rig_class значение rig_asset.get_control_rig_class()
716 Если not rig_class
717   Выбрасывает исключение — raise ValueError(f"Asset '{control_rig_asset_path}' has no CR class.")
718 Записывает в editor_system значение unreal.get_editor_subsystem(unreal.UnrealEditorSubsystem)
719 Записывает в world значение editor_system.get_editor_world()
720 Записывает в export_options значение unreal.AnimSeqExportOption()
721 Возвращает unreal.ControlRigSequencerLibrary.bake_to_control_rig( world, sequence, rig_class, export_options, reduce_keys, tolerance, binding, reset_controls=reset_controls )
```

<a id="sym-2109262"></a>

## load_anim_into_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 729 · function

```
bool load_anim_into_rig( cr_section: unreal.MovieSceneSection, anim_sequence_path: str, start_frame: int = 0, reset_controls: bool = True, key_reduce: bool = False, tolerance: float = 0.001 )
```

AST · строки 729–795

```
737 Операция — """Load an animation sequence into a Control Rig section.

    Finds the skeletal mesh component from the binding associated with
    the section's track.

    Args:
        cr_section: The Control Rig parameter section to load into.
        anim_sequence_path: Content path to the AnimSequence asset.
        start_frame: Frame at which to insert the animation.
        reset_controls: If True, reset controls to initial value per frame.
        key_reduce: If True, perform key reduction.
        tolerance: Key reduction tolerance.

    Returns:
        True if the load succeeded.
    """
753 Если not cr_section
754   Выбрасывает исключение — raise ValueError("cr_section is None.")
755 Записывает в anim_seq значение unreal.load_asset(anim_sequence_path)
756 Если not anim_seq
757   Выбрасывает исключение — raise ValueError(f"Could not load AnimSequence '{anim_sequence_path}'.")
758 Записывает в editor_system значение unreal.get_editor_subsystem(unreal.UnrealEditorSubsystem)
759 Записывает в world значение editor_system.get_editor_world()
761 Записывает в track значение cr_section.get_outer()
762 Записывает в sequence значение track.get_outer().get_outer()
764 Записывает в owner_binding значение None
765 Цикл — for b in sequence.get_bindings()
766   Если track in b.get_tracks()
767     Записывает в owner_binding значение b
768     Выходит из ближайшего цикла или switch — break
769 Если not owner_binding
770   Выбрасывает исключение — raise ValueError("Could not find the binding that owns this Control Rig track.")
771 Записывает в skel_comp значение None
772 Записывает в bound_objects значение unreal.SequencerTools.get_bound_objects( world, sequence, [owner_binding], sequence.get_playback_range() )
775 Цикл — for bo in bound_objects
776   Цикл — for obj in bo.bound_objects
777     Если isinstance(obj, unreal.SkeletalMeshComponent)
778       Записывает в skel_comp значение obj
779       Выходит из ближайшего цикла или switch — break
780     Если isinstance(obj, unreal.Actor)
781       Записывает в comp значение obj.get_component_by_class(unreal.SkeletalMeshComponent)
782       Если comp
783         Записывает в skel_comp значение comp
784         Выходит из ближайшего цикла или switch — break
785   Если skel_comp
786     Выходит из ближайшего цикла или switch — break
787 Если not skel_comp
788   Выбрасывает исключение — raise ValueError("Could not find a SkeletalMeshComponent on the CR track's binding.")
789 Возвращает unreal.ControlRigSequencerLibrary.load_anim_sequence_into_control_rig_section_with_range( cr_section, anim_seq, skel_comp, unreal.FrameNumber(value=start_frame), False, unreal.FrameNumber(value=0), unreal.FrameNumber(value=0), key_reduce=key_reduce, tolerance=tolerance, reset_controls=reset_controls )
```

<a id="sym-2109263"></a>

## collapse_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 799 · function

```
bool collapse_anim_layers( sequence: unreal.LevelSequence, control_rig_asset_path: str, reduce_keys: bool = False, tolerance: float = 0.001 )
```

AST · строки 799–819

```
805 Операция — """Collapse all sections and layers on a Control Rig track into one section.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        reduce_keys: If True, perform key reduction after collapsing.
        tolerance: Key reduction tolerance.

    Returns:
        True if collapsing succeeded.
    """
816 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track(sequence, control_rig_asset_path)
817 Возвращает unreal.ControlRigSequencerLibrary.collapse_control_rig_anim_layers( sequence, track, key_reduce=reduce_keys, tolerance=tolerance )
```

<a id="sym-2109264"></a>

## get_controls_mask

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 825 · function

```
bool get_controls_mask( section: unreal.MovieSceneSection, control_name: str )
```

AST · строки 825–842

```
829 Операция — """Check if a control is visible (unmasked) on a section.

    Args:
        section: The Control Rig parameter section.
        control_name: The control name to check.

    Returns:
        True if the control is visible, False if masked.
    """
838 Если not section
839   Выбрасывает исключение — raise ValueError("Section is None.")
840 Возвращает unreal.ControlRigSequencerLibrary.get_controls_mask( section, control_name )
```

<a id="sym-2109265"></a>

## set_controls_mask

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 846 · function

```
bool set_controls_mask( section: unreal.MovieSceneSection, control_names: list[str], visible: bool )
```

AST · строки 846–865

```
851 Операция — """Set the visibility mask for the specified controls on a section.

    Args:
        section: The Control Rig parameter section.
        control_names: List of control names to affect.
        visible: True to show, False to hide.
    """
858 Если not section
859   Выбрасывает исключение — raise ValueError("Section is None.")
860 Если not control_names
861   Выбрасывает исключение — raise ValueError("control_names is empty.")
862 Вызывает unreal.ControlRigSequencerLibrary.set_controls_mask( section, control_names, visible )
865 Возвращает True
```

<a id="sym-2109266"></a>

## show_all_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 869 · function

```
bool show_all_controls(section: unreal.MovieSceneSection)
```

AST · строки 869–878

```
870 Операция — """Show all controls on a Control Rig section (unmask everything).

    Args:
        section: The Control Rig parameter section.
    """
875 Если not section
876   Выбрасывает исключение — raise ValueError("Section is None.")
877 Вызывает unreal.ControlRigSequencerLibrary.show_all_controls(section)
878 Возвращает True
```

<a id="sym-2109267"></a>

## hide_all_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 882 · function

```
bool hide_all_controls(section: unreal.MovieSceneSection)
```

AST · строки 882–891

```
883 Операция — """Hide all controls on a Control Rig section (mask everything).

    Args:
        section: The Control Rig parameter section.
    """
888 Если not section
889   Выбрасывает исключение — raise ValueError("Section is None.")
890 Вызывает unreal.ControlRigSequencerLibrary.hide_all_controls(section)
891 Возвращает True
```

<a id="sym-2109268"></a>

## is_layered_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 897 · function

```
bool is_layered_control_rig( sequence: unreal.LevelSequence, control_rig_asset_path: str )
```

AST · строки 897–911

```
901 Операция — """Check if a Control Rig in the sequence is in layered mode.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.

    Returns:
        True if the rig is in layered mode.
    """
910 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
911 Возвращает unreal.ControlRigSequencerLibrary.is_layered_control_rig(rig)
```

<a id="sym-2109269"></a>

## set_layered_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 915 · function

```
bool set_layered_mode( sequence: unreal.LevelSequence, control_rig_asset_path: str, is_layered: bool )
```

AST · строки 915–933

```
920 Операция — """Set a Control Rig track to layered or absolute mode.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        is_layered: True for layered, False for absolute.

    Returns:
        True if the mode was set successfully.
    """
930 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track(sequence, control_rig_asset_path)
931 Возвращает unreal.ControlRigSequencerLibrary.set_control_rig_layered_mode( track, is_layered )
```

<a id="sym-2109270"></a>

## get_priority_order

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 937 · function

```
int get_priority_order( sequence: unreal.LevelSequence, control_rig_asset_path: str )
```

AST · строки 937–951

```
941 Операция — """Get the evaluation priority order of a Control Rig track.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.

    Returns:
        The priority order integer.
    """
950 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track(sequence, control_rig_asset_path)
951 Возвращает unreal.ControlRigSequencerLibrary.get_control_rig_priority_order(track)
```

<a id="sym-2109271"></a>

## set_priority_order

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 955 · function

```
bool set_priority_order( sequence: unreal.LevelSequence, control_rig_asset_path: str, order: int )
```

AST · строки 955–969

```
960 Операция — """Set the evaluation priority order of a Control Rig track.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        order: The priority order value to set.
    """
967 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track(sequence, control_rig_asset_path)
968 Вызывает unreal.ControlRigSequencerLibrary.set_control_rig_priority_order(track, order)
969 Возвращает True
```

<a id="sym-2109272"></a>

## is_fk_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 973 · function

```
bool is_fk_control_rig( sequence: unreal.LevelSequence, control_rig_asset_path: str )
```

AST · строки 973–987

```
977 Операция — """Check if a Control Rig is an FK Control Rig.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.

    Returns:
        True if the rig is an FK Control Rig.
    """
986 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
987 Возвращает unreal.ControlRigSequencerLibrary.is_fk_control_rig(rig)
```

<a id="sym-2109273"></a>

## set_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 993 · function

```
bool set_space( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, space_type: str, frame: int, space_target: str = "" )
```

AST · строки 993–1038

```
1001 Операция — """Set the space for a Control Rig control at a given frame.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the control.
        space_type: One of 'world', 'default_parent', 'control', or 'bone'.
            For 'control' or 'bone', space_target must name the element.
        frame: Frame at which to set the space switch key.
        space_target: For 'control' or 'bone' types, the name of the
            target element. Ignored for 'world' and 'default_parent'.

    Returns:
        True if the space key was set successfully.
    """
1016 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1017 Записывает в st значение space_type.lower()
1018 Если st == "world"
1019   Записывает в space_key значение unreal.ControlRigSequencerLibrary.get_world_space_reference_key()
1020 Иначе, если st == "default_parent"
1021   Записывает в space_key значение unreal.ControlRigSequencerLibrary.get_default_parent_key()
1022 Иначе, если st == "control"
1023   Если not space_target
1024     Выбрасывает исключение — raise ValueError("space_target is required for space_type 'control'.")
1025   Записывает в space_key значение unreal.RigElementKey(name=space_target, type=unreal.RigElementType.CONTROL)
1026 Иначе, если st == "bone"
1027   Если not space_target
1028     Выбрасывает исключение — raise ValueError("space_target is required for space_type 'bone'.")
1029   Записывает в space_key значение unreal.RigElementKey(name=space_target, type=unreal.RigElementType.BONE)
1030 Иначе
1031   Выбрасывает исключение — raise ValueError( f"Invalid space_type '{space_type}'. " "Must be 'world', 'default_parent', 'control', or 'bone'." )
1035 Возвращает unreal.ControlRigSequencerLibrary.set_control_rig_space( sequence, rig, control_name, space_key, unreal.FrameNumber(value=frame) )
```

<a id="sym-2109274"></a>

## move_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1042 · function

```
bool move_space( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, old_frame: int, new_frame: int )
```

AST · строки 1042–1066

```
1049 Операция — """Move a space-switch key from one frame to another.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the control.
        old_frame: The current frame of the space key.
        new_frame: The new frame to move the space key to.

    Returns:
        True if the move succeeded.
    """
1061 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1062 Возвращает unreal.ControlRigSequencerLibrary.move_control_rig_space( sequence, rig, control_name, unreal.FrameNumber(value=old_frame), unreal.FrameNumber(value=new_frame) )
```

<a id="sym-2109275"></a>

## delete_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1070 · function

```
bool delete_space( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 1070–1092

```
1076 Операция — """Delete a space-switch key at a specific frame.

    Performs compensation to the new space automatically.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the control.
        frame: Frame of the space key to delete.

    Returns:
        True if the deletion succeeded.
    """
1089 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1090 Возвращает unreal.ControlRigSequencerLibrary.delete_control_rig_space( sequence, rig, control_name, unreal.FrameNumber(value=frame) )
```

<a id="sym-2109276"></a>

## bake_space

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1096 · function

```
bool bake_space( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_names: list[str], start_frame: int, end_frame: int, reduce_keys: bool = False, tolerance: float = 0.001 )
```

AST · строки 1096–1127

```
1105 Операция — """Bake Control Rig controls' space over a frame range.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_names: Names of controls to bake.
        start_frame: Start of the bake range.
        end_frame: End of the bake range.
        reduce_keys: If True, perform key reduction after baking.
        tolerance: Key reduction tolerance.

    Returns:
        True if the bake succeeded.
    """
1119 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1120 Записывает в settings значение unreal.RigSpacePickerBakeSettings()
1121 Записывает в settings.start_frame значение unreal.FrameNumber(value=start_frame)
1122 Записывает в settings.end_frame значение unreal.FrameNumber(value=end_frame)
1123 Записывает в settings.reduce_keys значение reduce_keys
1124 Записывает в settings.tolerance значение tolerance
1125 Возвращает unreal.ControlRigSequencerLibrary.bake_control_rig_space( sequence, rig, control_names, settings )
```

<a id="sym-2109277"></a>

## tween_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1133 · function

```
bool tween_control_rig( sequence: unreal.LevelSequence, control_rig_asset_path: str, tween_value: float )
```

AST · строки 1133–1153

```
1138 Операция — """Perform a tween operation on a Control Rig at the current Sequencer time.

    The tween blends between the previous and next keyframe values.

    Args:
        sequence: The LevelSequence (must be open in Sequencer).
        control_rig_asset_path: Path to identify which Control Rig.
        tween_value: Blend value from -1.0 (previous key) to 1.0 (next key).

    Returns:
        True if tween succeeded.
    """
1150 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1151 Возвращает unreal.ControlRigSequencerLibrary.tween_control_rig( sequence, rig, tween_value )
```

<a id="sym-2109278"></a>

## blend_values_on_selected

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1157 · function

```
bool blend_values_on_selected( sequence: unreal.LevelSequence, operation: str, blend_value: float )
```

AST · строки 1157–1192

```
1162 Операция — """Perform a blend operation on selected keys or controls.

    Args:
        sequence: The LevelSequence (must be open in Sequencer).
        operation: The blend operation. One of: 'tween',
            'blend_to_neighbor', 'push_pull', 'blend_relative',
            'blend_to_ease', 'smooth_rough'.
        blend_value: Blend value, typically -1.0 to 1.0.

    Returns:
        True if the blend succeeded.
    """
1174 Если not sequence
1175   Выбрасывает исключение — raise ValueError("Sequence is None.")
1176 Записывает в op_map значение { "tween": unreal.AnimToolBlendOperation.TWEEN, "blend_to_neighbor": unreal.AnimToolBlendOperation.BLEND_TO_NEIGHBOR, "push_pull": unreal.AnimToolBlendOperation.PUSH_PULL, "blend_relative": unreal.AnimToolBlendOperation.BLEND_RELATIVE, "blend_to_ease": unreal.AnimToolBlendOperation.BLEND_TO_EASE, "smooth_rough": unreal.AnimToolBlendOperation.SMOOTH_ROUGH, }
1184 Записывает в op_lower значение operation.lower()
1185 Если op_lower not in op_map
1186   Выбрасывает исключение — raise ValueError( f"Invalid operation '{operation}'. Must be one of: " f"{', '.join(op_map.keys())}" )
1190 Возвращает unreal.ControlRigSequencerLibrary.blend_values_on_selected( sequence, op_map[op_lower], blend_value )
```

<a id="sym-2109279"></a>

## snap_control_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1198 · function

```
bool snap_control_rig( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_names: list[str], target_actor_name: str, start_frame: int, end_frame: int, keep_offset: bool = False, snap_position: bool = True, snap_rotation: bool = True, snap_scale: bool = False )
```

AST · строки 1198–1255

```
1210 Операция — """Snap Control Rig controls to a target actor over a frame range.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_names: Names of controls to snap.
        target_actor_name: Name or label of the target actor in the level.
        start_frame: Start frame of the snap range.
        end_frame: End frame of the snap range.
        keep_offset: If True, maintain the initial offset.
        snap_position: If True, snap position.
        snap_rotation: If True, snap rotation.
        snap_scale: If True, snap scale.

    Returns:
        True if the snap succeeded.
    """
1227 Если not sequence
1228   Выбрасывает исключение — raise ValueError("Sequence is None.")
1229 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1230 Записывает в editor_system значение unreal.get_editor_subsystem(unreal.UnrealEditorSubsystem)
1231 Записывает в world значение editor_system.get_editor_world()
1232 Записывает в actors значение unreal.GameplayStatics.get_all_actors_of_class(world, unreal.Actor)
1233 Записывает в target_actor значение None
1234 Цикл — for a in actors
1235   Если target_actor_name in a.get_actor_label() or target_actor_name in a.get_name()
1236     Записывает в target_actor значение a
1237     Выходит из ближайшего цикла или switch — break
1238 Если not target_actor
1239   Выбрасывает исключение — raise ValueError(f"Target actor '{target_actor_name}' not found in level.")
1240 Записывает в snap_settings значение unreal.ControlRigSnapSettings()
1241 Записывает в snap_settings.keep_offset значение keep_offset
1242 Записывает в snap_settings.snap_position значение snap_position
1243 Записывает в snap_settings.snap_rotation значение snap_rotation
1244 Записывает в snap_settings.snap_scale значение snap_scale
1245 Записывает в child_selection значение unreal.ControlRigSnapperSelection()
1246 Записывает в child_selection.control_rig значение rig
1247 Записывает в child_selection.control_names значение control_names
1248 Записывает в parent_selection значение unreal.ControlRigSnapperSelection()
1249 Записывает в parent_selection.actors значение [target_actor]
1250 Возвращает unreal.ControlRigSequencerLibrary.snap_control_rig( sequence, unreal.FrameNumber(value=start_frame), unreal.FrameNumber(value=end_frame), child_selection, parent_selection, snap_settings )
```

<a id="sym-2109280"></a>

## get_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1261 · function

```
str get_anim_layers()
```

AST · строки 1261–1276

```
1262 Операция — """Get all animation layers from the active Sequencer.

    Returns:
        JSON string with a list of layer objects, each containing
        'index' and 'name'.
    """
1269 Записывает в layers значение unreal.ControlRigSequencerLibrary.get_anim_layers(True)
1270 Записывает в result значение []
1271 Цикл — for i, layer in enumerate(layers)
1272   Вызывает result.append({ "index": i, "name": str(layer.get_name()), })
1276 Возвращает json.dumps(result)
```

<a id="sym-2109281"></a>

## add_layer_from_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1280 · function

```
int add_layer_from_selection()
```

AST · строки 1280–1286

```
1281 Операция — """Add an animation layer from the currently selected objects in Sequencer.

    Returns:
        The index of the newly created animation layer.
    """
1286 Возвращает unreal.ControlRigSequencerLibrary.add_anim_layer_from_selection()
```

<a id="sym-2109282"></a>

## delete_anim_layer

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1290 · function

```
bool delete_anim_layer(index: int)
```

AST · строки 1290–1299

```
1291 Операция — """Delete an animation layer at the specified index.

    Args:
        index: The index of the layer to delete.

    Returns:
        True if the layer was deleted successfully.
    """
1299 Возвращает unreal.ControlRigSequencerLibrary.delete_anim_layer(index)
```

<a id="sym-2109283"></a>

## duplicate_anim_layer

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1303 · function

```
int duplicate_anim_layer(index: int)
```

AST · строки 1303–1312

```
1304 Операция — """Duplicate an animation layer at the specified index.

    Args:
        index: The index of the layer to duplicate.

    Returns:
        The index of the newly created duplicate layer, or -1 on failure.
    """
1312 Возвращает unreal.ControlRigSequencerLibrary.duplicate_anim_layer(index)
```

<a id="sym-2109284"></a>

## reorder_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1316 · function

```
bool reorder_anim_layers(old_index: int, new_index: int)
```

AST · строки 1316–1330

```
1317 Операция — """Move an animation layer from one index to another.

    Cannot move the base layer (index 0).

    Args:
        old_index: Current index of the layer to move.
        new_index: Target index to move the layer to.

    Returns:
        True if the reorder succeeded.
    """
1328 Возвращает unreal.ControlRigSequencerLibrary.reorder_anim_layers( old_index, new_index )
```

<a id="sym-2109285"></a>

## merge_anim_layers

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1334 · function

```
bool merge_anim_layers(indices: list[int])
```

AST · строки 1334–1350

```
1335 Операция — """Merge specified animation layers into one.

    Merges onto the layer with the lowest index.

    Args:
        indices: List of layer indices to merge.

    Returns:
        True if the merge succeeded.
    """
1345 Если not indices
1346   Выбрасывает исключение — raise ValueError("indices is empty.")
1347 Записывает в settings значение unreal.MergeAnimLayerSettings()
1348 Возвращает unreal.ControlRigSequencerLibrary.merge_anim_layers_with_settings( indices, settings )
```

<a id="sym-2109286"></a>

## select_mirrored_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1356 · function

```
bool select_mirrored_controls()
```

AST · строки 1356–1362

```
1357 Операция — """Select the mirrored counterparts of the currently selected controls.

    Replaces the current selection with mirrored controls.
    """
1361 Вызывает unreal.ControlRigSequencerLibrary.select_mirrored_controls()
1362 Возвращает True
```

<a id="sym-2109287"></a>

## mirror_selected_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1366 · function

```
bool mirror_selected_controls()
```

AST · строки 1366–1369

```
1367 Операция — """Apply a mirrored pose to the currently selected controls."""
1368 Вызывает unreal.ControlRigSequencerLibrary.mirror_selected_controls()
1369 Возвращает True
```

<a id="sym-2109288"></a>

## zero_transforms

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1375 · function

```
bool zero_transforms( selection_only: bool = True, include_channels: bool = True )
```

AST · строки 1375–1390

```
1379 Операция — """Reset Control Rig transforms to their default (usually zero) values.

    Args:
        selection_only: If True, only reset controls on rigs with
            selected controls. If False, reset all.
        include_channels: If True, include channels in addition to
            parent controls.
    """
1387 Вызывает unreal.ControlRigSequencerLibrary.zero_transforms( selection_only, include_channels )
1390 Возвращает True
```

<a id="sym-2109289"></a>

## get_selected_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1394 · function

```
list[str] get_selected_controls( sequence: unreal.LevelSequence, control_rig_asset_path: str )
```

AST · строки 1394–1408

```
1398 Операция — """Get the currently selected controls on a Control Rig.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.

    Returns:
        List of selected control names.
    """
1407 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1408 Возвращает [str(n) for n in rig.current_control_selection()]
```

<a id="sym-2109290"></a>

## select_control

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1412 · function

```
bool select_control( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, selected: bool = True )
```

AST · строки 1412–1428

```
1418 Операция — """Select or deselect a control on a Control Rig.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        control_name: Name of the control.
        selected: True to select, False to deselect.
    """
1426 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1427 Вызывает rig.select_control(control_name, selected)
1428 Возвращает True
```

<a id="sym-2109291"></a>

## clear_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1432 · function

```
bool clear_selection()
```

AST · строки 1432–1435

```
1433 Операция — """Clear the current Control Rig control selection."""
1434 Вызывает unreal.ControlRigSequencerLibrary.clear_selection()
1435 Возвращает True
```

<a id="sym-2109292"></a>

## frame_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1439 · function

```
bool frame_selection()
```

AST · строки 1439–1442

```
1440 Операция — """Frame the viewport to the current Control Rig control selection."""
1441 Вызывает unreal.ControlRigSequencerLibrary.frame_selection()
1442 Возвращает True
```

<a id="sym-2109293"></a>

## export_fbx_from_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1448 · function

```
bool export_fbx_from_rig( sequence: unreal.LevelSequence, control_rig_asset_path: str, export_file_path: str, ascii: bool = False )
```

AST · строки 1448–1475

```
1454 Операция — """Export an FBX file from a Control Rig section.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        export_file_path: File system path for the output FBX file.
        ascii: If True, export in ASCII format instead of binary.

    Returns:
        True if the export succeeded.
    """
1465 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track(sequence, control_rig_asset_path)
1466 Записывает в sections значение track.get_sections()
1467 Если not sections
1468   Выбрасывает исключение — raise ValueError("No sections found on the Control Rig track.")
1469 Записывает в section значение sections[0]
1470 Записывает в settings значение unreal.MovieSceneUserExportFBXControlRigSettings()
1471 Записывает в settings.export_file_path значение export_file_path
1472 Записывает в settings.ascii значение ascii
1473 Возвращает unreal.ControlRigSequencerLibrary.export_fbx_from_control_rig_section( sequence, section, settings )
```

<a id="sym-2109294"></a>

## import_fbx_to_rig

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1479 · function

```
bool import_fbx_to_rig( sequence: unreal.LevelSequence, control_rig_asset_path: str, import_file_path: str, selected_controls: list[str] )
```

AST · строки 1479–1509

```
1485 Операция — """Import an FBX file onto a Control Rig track.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.
        import_file_path: File system path to the FBX file to import.
        selected_controls: Optional list of control names to import onto.
            If provided, only these controls will be affected.

    Returns:
        True if the import succeeded.
    """
1497 Записывает в _, track значение SequencerControlRigTools._find_rig_and_track(sequence, control_rig_asset_path)
1498 Записывает в sections значение track.get_sections()
1499 Записывает в section значение sections[0] if sections else None
1500 Записывает в editor_system значение unreal.get_editor_subsystem(unreal.UnrealEditorSubsystem)
1501 Записывает в world значение editor_system.get_editor_world()
1502 Записывает в control_list значение selected_controls if selected_controls else []
1503 Записывает в settings значение unreal.MovieSceneUserImportFBXControlRigSettings()
1504 Если selected_controls
1505   Записывает в settings.import_onto_selected_controls значение True
1506 Возвращает unreal.ControlRigSequencerLibrary.import_fbx_to_control_rig_track( world, sequence, track, section, control_list, settings, import_file_path )
```

<a id="sym-2109295"></a>

## find_or_create_track

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1514 · function

```
str find_or_create_track( sequence: unreal.LevelSequence, binding: unreal.SequencerBindingProxy, control_rig_asset_path: str, is_layered: bool = False )
```

AST · строки 1514–1570

```
1520 Операция — """Add a Control Rig track to a binding using a Control Rig asset.

    This is the standard way to add a Control Rig to Sequencer.
    Uses ControlRigSequencerLibrary.find_or_create_control_rig_track.

    Args:
        sequence: The LevelSequence.
        binding: The binding to add the CR track to.
        control_rig_asset_path: Path to the CR asset (e.g.
            '/Game/Rigs/CR_Mannequin_Body').
        is_layered: If True, create as a layered Control Rig.

    Returns:
        JSON string with 'track' refPath and 'control_rig' info.
    """
1536 Если not sequence
1537   Выбрасывает исключение — raise ValueError("Sequence is None.")
1538 Записывает в rig_asset значение unreal.load_asset(control_rig_asset_path)
1539 Если not rig_asset
1540   Выбрасывает исключение — raise ValueError( f"Could not load Control Rig asset '{control_rig_asset_path}'." )
1543 Записывает в rig_class значение rig_asset.get_control_rig_class()
1544 Если not rig_class
1545   Выбрасывает исключение — raise ValueError( f"Asset '{control_rig_asset_path}' has no Control Rig class." )
1548 Записывает в editor_system значение unreal.get_editor_subsystem( unreal.UnrealEditorSubsystem )
1551 Записывает в world значение editor_system.get_editor_world()
1552 Записывает в track значение unreal.ControlRigSequencerLibrary.find_or_create_control_rig_track( world, sequence, rig_class, binding, is_layered_control_rig=is_layered )
1556 Если not track
1557   Выбрасывает исключение — raise ValueError( f"Failed to create Control Rig track for '{control_rig_asset_path}'." )
1561 Записывает в rigs значение unreal.ControlRigSequencerLibrary.get_control_rigs(sequence)
1562 Записывает в cr_name значение None
1563 Цикл — for p in rigs
1564   Если p.track == track
1565     Записывает в cr_name значение str(p.control_rig.get_name())
1566     Выходит из ближайшего цикла или switch — break
1567 Возвращает json.dumps({ "track": str(track.get_path_name()), "control_rig": cr_name, })
```

<a id="sym-2109296"></a>

## get_control_rigs

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1574 · function

```
str get_control_rigs( sequence: unreal.LevelSequence )
```

AST · строки 1574–1601

```
1577 Операция — """Get all Control Rigs currently in the sequence.

    Returns proxy objects with track and rig references.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        JSON string with list of CR info objects containing
        'track', 'control_rig_name', and 'is_layered'.
    """
1589 Если not sequence
1590   Выбрасывает исключение — raise ValueError("Sequence is None.")
1591 Записывает в proxies значение unreal.ControlRigSequencerLibrary.get_control_rigs(sequence)
1592 Записывает в result значение []
1593 Цикл — for p in proxies
1594   Вызывает result.append({ "track": str(p.track.get_path_name()), "control_rig_name": str(p.control_rig.get_name()), "is_layered": unreal.ControlRigSequencerLibrary.is_layered_control_rig( p.control_rig ), })
1601 Возвращает json.dumps(result)
```

<a id="sym-2109297"></a>

## get_controls_info

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1605 · function

```
str get_controls_info( sequence: unreal.LevelSequence, control_rig_asset_path: str )
```

AST · строки 1605–1647

```
1609 Операция — """Get all controls on a Control Rig with their names and types.

    Returns a list of controls with name and type so the caller can
    find controls of a specific type (e.g. find a Float control to
    use with set_float).

    Possible types: Bool, Float, Integer, Vector2D, Position,
    Rotator, Scale, Transform, TransformNoScale, EulerTransform.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which Control Rig.

    Returns:
        JSON string with a list of objects, each with 'name' and 'type'.
    """
1626 Если not sequence
1627   Выбрасывает исключение — raise ValueError("Sequence is None.")
1628 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1629 Записывает в hierarchy значение rig.get_hierarchy()
1630 Записывает в controls значение rig.get_sorted_controls()
1631 Записывает в result значение []
1632 Цикл — for ctrl_name in controls
1633   Записывает в name значение str(ctrl_name)
1634   Записывает в key значение unreal.RigElementKey( type=unreal.RigElementType.CONTROL, name=name )
1637   Записывает в elem значение hierarchy.find_control(key)
1638   Если elem
1639     Защищённый блок — try
1640       Записывает в ct значение str(elem.settings.control_type)
1642       Если '.' in ct and ':' in ct
1643         Записывает в ct значение ct.split('.')[1].split(':')[0]
1644       Обработчик исключения — except Exception
1645         Записывает в ct значение "Unknown"
1646     Вызывает result.append({"name": name, "type": ct})
1647 Возвращает json.dumps(result)
```

<a id="sym-2109298"></a>

## set_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1651 · function

```
bool set_transform( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int, location_x: float = 0.0, location_y: float = 0.0, location_z: float = 0.0, rotation_pitch: float = 0.0, rotation_yaw: float = 0.0, rotation_roll: float = 0.0, set_key: bool = True )
```

AST · строки 1651–1703

```
1660 Операция — """Set a transform value on a Control Rig control and optionally key it.

    Uses ControlRigSequencerLibrary.set_local_control_rig_transform.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which CR (used to find the rig).
        control_name: The control name (e.g. 'body_ctrl').
        frame: The frame number.
        location_x: X location.
        location_y: Y location.
        location_z: Z location.
        rotation_pitch: Pitch rotation in degrees.
        rotation_yaw: Yaw rotation in degrees.
        rotation_roll: Roll rotation in degrees.
        set_key: If True, set a keyframe at this frame.
    """
1677 Если not sequence
1678   Выбрасывает исключение — raise ValueError("Sequence is None.")
1679 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1680 Записывает в frame_num значение unreal.FrameNumber(value=frame)
1681 Записывает в ctrl_type значение SequencerControlRigTools._get_control_type(rig, control_name)
1682 Если ctrl_type == unreal.RigControlType.EULER_TRANSFORM
1683   Записывает в euler значение unreal.EulerTransform()
1684   Записывает в euler.location значение unreal.Vector(location_x, location_y, location_z)
1685   Записывает в euler.rotation значение unreal.Rotator( pitch=rotation_pitch, yaw=rotation_yaw, roll=rotation_roll )
1688   Записывает в euler.scale значение unreal.Vector(1.0, 1.0, 1.0)
1689   Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_euler_transform( sequence, rig, control_name, frame_num, euler, set_key=set_key )
1693 Иначе
1694   Записывает в transform значение unreal.Transform( location=[location_x, location_y, location_z], rotation=[rotation_pitch, rotation_yaw, rotation_roll], scale=[1.0, 1.0, 1.0] )
1699   Вызывает unreal.ControlRigSequencerLibrary.set_local_control_rig_transform( sequence, rig, control_name, frame_num, transform, set_key=set_key )
1703 Возвращает True
```

<a id="sym-2109299"></a>

## get_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1707 · function

```
str get_transform( sequence: unreal.LevelSequence, control_rig_asset_path: str, control_name: str, frame: int )
```

AST · строки 1707–1748

```
1713 Операция — """Get the transform value of a Control Rig control at a frame.

    Automatically detects whether the control is a Transform or
    EulerTransform type and uses the appropriate API.

    Args:
        sequence: The LevelSequence.
        control_rig_asset_path: Path to identify which CR.
        control_name: The control name (e.g. 'body_ctrl').
        frame: The frame number.

    Returns:
        JSON string with 'location' and 'rotation' dicts.
    """
1728 Если not sequence
1729   Выбрасывает исключение — raise ValueError("Sequence is None.")
1730 Записывает в rig значение SequencerControlRigTools._find_rig(sequence, control_rig_asset_path)
1731 Записывает в frame_num значение unreal.FrameNumber(value=frame)
1732 Записывает в ctrl_type значение SequencerControlRigTools._get_control_type(rig, control_name)
1733 Если ctrl_type == unreal.RigControlType.EULER_TRANSFORM
1734   Записывает в t значение unreal.ControlRigSequencerLibrary.get_local_control_rig_euler_transform( sequence, rig, control_name, frame_num )
1737   Возвращает json.dumps({ "location": {"x": t.location.x, "y": t.location.y, "z": t.location.z}, "rotation": {"pitch": t.rotation.pitch, "yaw": t.rotation.yaw, "roll": t.rotation.roll}, })
1741 Иначе
1742   Записывает в t значение unreal.ControlRigSequencerLibrary.get_local_control_rig_transform( sequence, rig, control_name, frame_num )
1745   Возвращает json.dumps({ "location": {"x": t.translation.x, "y": t.translation.y, "z": t.translation.z}, "rotation": {"pitch": t.rotation.rotator().pitch, "yaw": t.rotation.rotator().yaw, "roll": t.rotation.rotator().roll}, })
```

<a id="sym-2109300"></a>

## _get_animation_mode_settings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1753 · function

```
_get_animation_mode_settings()
```

AST · строки 1753–1763

```
1754 Операция — """Internal: load ControlRigEditModeSettings CDO."""
1755 Записывает в settings_class значение unreal.load_class( None, '/Script/ControlRigEditor.ControlRigEditModeSettings' )
1758 Если settings_class is None
1759   Выбрасывает исключение — raise ValueError( "Could not load ControlRigEditModeSettings. ControlRigEditor " "module may not be available." )
1763 Возвращает unreal.get_default_object(settings_class)
```

<a id="sym-2109301"></a>

## _get_transform_gizmo_settings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1766 · function

```
_get_transform_gizmo_settings()
```

AST · строки 1766–1783

```
1767 Операция — """Internal: load UTransformGizmoEditorSettings CDO.

    The CR-specific GizmoScale UPROPERTY on UControlRigEditModeSettings
    was removed in UE 5.8 ('the ControlRigEditMode-specific gizmo scale
    feature has been removed'). The editor-wide gizmo size now lives in
    UTransformGizmoEditorSettings::TransformGizmoSize.
    """
1774 Записывает в settings_class значение unreal.load_class( None, '/Script/EditorInteractiveToolsFramework.TransformGizmoEditorSettings' )
1778 Если settings_class is None
1779   Выбрасывает исключение — raise ValueError( "Could not load TransformGizmoEditorSettings. " "EditorInteractiveToolsFramework module may not be available." )
1783 Возвращает unreal.get_default_object(settings_class)
```

<a id="sym-2109302"></a>

## get_anim_mode_gizmo_scale

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1787 · function

```
float get_anim_mode_gizmo_scale()
```

AST · строки 1787–1798

```
1788 Операция — """Get the editor's transform gizmo size.

    Reads UTransformGizmoEditorSettings::TransformGizmoSize. The CR-specific
    gizmo scale was removed in UE 5.8 in favor of this editor-wide setting,
    so this affects every transform gizmo (level, sequencer, CR, etc.).

    Returns:
        The transform gizmo size offset. Default 0.0; range -10..150.
    """
1797 Записывает в settings значение SequencerControlRigTools._get_transform_gizmo_settings()
1798 Возвращает float(settings.get_editor_property('TransformGizmoSize'))
```

<a id="sym-2109303"></a>

## set_anim_mode_gizmo_scale

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1802 · function

```
bool set_anim_mode_gizmo_scale(scale: float)
```

AST · строки 1802–1816

```
1803 Операция — """Set the editor's transform gizmo size.

    Writes UTransformGizmoEditorSettings::TransformGizmoSize. The CR-specific
    gizmo scale was removed in UE 5.8 in favor of this editor-wide setting.

    Args:
        scale: Gizmo size offset, clamped to [-10.0, 150.0]. 0.0 is default.

    Returns:
        True on success.
    """
1814 Записывает в settings значение SequencerControlRigTools._get_transform_gizmo_settings()
1815 Вызывает settings.set_editor_property('TransformGizmoSize', float(scale))
1816 Возвращает True
```

<a id="sym-2109304"></a>

## get_anim_mode_hierarchy

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1820 · function

```
bool get_anim_mode_hierarchy()
```

AST · строки 1820–1827

```
1821 Операция — """Get whether the Animation Mode draws hierarchy lines/dots.

    Returns:
        True if hierarchy display is on.
    """
1826 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1827 Возвращает bool(settings.get_editor_property('bDisplayHierarchy'))
```

<a id="sym-2109305"></a>

## set_anim_mode_hierarchy

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1831 · function

```
bool set_anim_mode_hierarchy(enabled: bool)
```

AST · строки 1831–1842

```
1832 Операция — """Toggle the Animation Mode hierarchy lines/dots display.

    Args:
        enabled: True to show, False to hide.

    Returns:
        True on success.
    """
1840 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1841 Вызывает settings.set_editor_property('bDisplayHierarchy', bool(enabled))
1842 Возвращает True
```

<a id="sym-2109306"></a>

## get_anim_mode_nulls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1846 · function

```
bool get_anim_mode_nulls()
```

AST · строки 1846–1853

```
1847 Операция — """Get whether the Animation Mode draws nulls.

    Returns:
        True if null display is on.
    """
1852 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1853 Возвращает bool(settings.get_editor_property('bDisplayNulls'))
```

<a id="sym-2109307"></a>

## set_anim_mode_nulls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1857 · function

```
bool set_anim_mode_nulls(enabled: bool)
```

AST · строки 1857–1868

```
1858 Операция — """Toggle the Animation Mode nulls display.

    Args:
        enabled: True to show, False to hide.

    Returns:
        True on success.
    """
1866 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1867 Вызывает settings.set_editor_property('bDisplayNulls', bool(enabled))
1868 Возвращает True
```

<a id="sym-2109308"></a>

## get_anim_mode_hide_manips

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1872 · function

```
bool get_anim_mode_hide_manips()
```

AST · строки 1872–1879

```
1873 Операция — """Get whether Animation Mode hides all manipulators.

    Returns:
        True if manipulators are hidden.
    """
1878 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1879 Возвращает bool(settings.get_editor_property('bHideControlShapes'))
```

<a id="sym-2109309"></a>

## set_anim_mode_hide_manips

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1883 · function

```
bool set_anim_mode_hide_manips(hide: bool)
```

AST · строки 1883–1894

```
1884 Операция — """Toggle whether Animation Mode hides all manipulators.

    Args:
        hide: True to hide all controls and gizmos.

    Returns:
        True on success.
    """
1892 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1893 Вызывает settings.set_editor_property('bHideControlShapes', bool(hide))
1894 Возвращает True
```

<a id="sym-2109310"></a>

## get_anim_mode_only_rig_sel

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1898 · function

```
bool get_anim_mode_only_rig_sel()
```

AST · строки 1898–1905

```
1899 Операция — """Get whether Animation Mode restricts viewport selection to rig controls.

    Returns:
        True if only rig controls are selectable.
    """
1904 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1905 Возвращает bool(settings.get_editor_property('bOnlySelectRigControls'))
```

<a id="sym-2109311"></a>

## set_anim_mode_only_rig_sel

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1909 · function

```
bool set_anim_mode_only_rig_sel(only_rig: bool)
```

AST · строки 1909–1920

```
1910 Операция — """Toggle Animation Mode restricting viewport selection to rig controls.

    Args:
        only_rig: True to only allow selecting rig controls in viewport.

    Returns:
        True on success.
    """
1918 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1919 Вызывает settings.set_editor_property('bOnlySelectRigControls', bool(only_rig))
1920 Возвращает True
```

<a id="sym-2109312"></a>

## get_anim_mode_local_spaces

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1924 · function

```
bool get_anim_mode_local_spaces()
```

AST · строки 1924–1931

```
1925 Операция — """Get whether multi-select transforms act in each control's own space.

    Returns:
        True if each selected control transforms in its own local space.
    """
1930 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1931 Возвращает bool(settings.get_editor_property('bLocalTransformsInEachLocalSpace'))
```

<a id="sym-2109313"></a>

## set_anim_mode_local_spaces

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/controlrig_sequencer.py, строка 1935 · function

```
bool set_anim_mode_local_spaces(enabled: bool)
```

AST · строки 1935–1951

```
1936 Операция — """Toggle multi-select transforms acting in each control's own space.

    When True, transforming multiple selected controls respects each
    control's own local space. When False, all use a shared reference.

    Args:
        enabled: True to enable per-control local space.

    Returns:
        True on success.
    """
1947 Записывает в settings значение SequencerControlRigTools._get_animation_mode_settings()
1948 Вызывает settings.set_editor_property( 'bLocalTransformsInEachLocalSpace', bool(enabled) )
1951 Возвращает True
```

<a id="sym-2109314"></a>

## convert_to_spawnable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 18 · function

```
list[unreal.SequencerBindingProxy] convert_to_spawnable( binding: unreal.SequencerBindingProxy, )
```

AST · строки 18–30

```
21 Операция — """Convert a possessable binding to a spawnable.

    Args:
        binding: The possessable binding to convert.

    Returns:
        List of new spawnable SequencerBindingProxy objects.
    """
29 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
30 Возвращает list(subsystem.convert_to_spawnable(binding))
```

<a id="sym-2109315"></a>

## convert_to_possessable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 34 · function

```
unreal.SequencerBindingProxy convert_to_possessable( binding: unreal.SequencerBindingProxy, )
```

AST · строки 34–46

```
37 Операция — """Convert a spawnable binding to a possessable.

    Args:
        binding: The spawnable binding to convert.

    Returns:
        The new possessable SequencerBindingProxy.
    """
45 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
46 Возвращает subsystem.convert_to_possessable(binding)
```

<a id="sym-2109316"></a>

## convert_to_custom_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 50 · function

```
unreal.SequencerBindingProxy convert_to_custom_binding( binding: unreal.SequencerBindingProxy, binding_type_class: str, )
```

AST · строки 50–69

```
54 Операция — """Convert a binding to a custom binding type.

    Args:
        binding: The binding to convert.
        binding_type_class: Full class path of the custom binding type.

    Returns:
        The converted SequencerBindingProxy.
    """
63 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
64 Записывает в cls значение unreal.load_class(None, binding_type_class)
65 Если cls is None
66   Выбрасывает исключение — raise ValueError( f"Could not load binding type class '{binding_type_class}'." )
69 Возвращает subsystem.convert_to_custom_binding(binding, cls)
```

<a id="sym-2109317"></a>

## get_custom_binding_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 73 · function

```
str get_custom_binding_type( binding: unreal.SequencerBindingProxy, )
```

AST · строки 73–91

```
76 Операция — """Get the custom binding class for a binding.

    Returns the class path of the custom binding type, or an empty
    string for standard possessable bindings.

    Args:
        binding: The binding to query.

    Returns:
        Class path string, or empty string.
    """
87 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
88 Записывает в cls значение subsystem.get_custom_binding_type(binding)
89 Если cls is None
90   Возвращает ""
91 Возвращает cls.get_path_name()
```

<a id="sym-2109318"></a>

## get_custom_binding_objects

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 95 · function

```
list[unreal.MovieSceneCustomBinding] get_custom_binding_objects( binding: unreal.SequencerBindingProxy, )
```

AST · строки 95–107

```
98 Операция — """Get the custom binding instances for a binding.

    Args:
        binding: The binding to query.

    Returns:
        List of UMovieSceneCustomBinding objects.
    """
106 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
107 Возвращает list(subsystem.get_custom_binding_objects(binding))
```

<a id="sym-2109319"></a>

## get_custom_bindings_of_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 111 · function

```
list[unreal.SequencerBindingProxy] get_custom_bindings_of_type( binding_type_class: str, )
```

AST · строки 111–128

```
114 Операция — """Find all bindings of a given custom type in the current sequence.

    Args:
        binding_type_class: Full class path of the custom binding type.

    Returns:
        List of matching SequencerBindingProxy objects.
    """
122 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
123 Записывает в cls значение unreal.load_class(None, binding_type_class)
124 Если cls is None
125   Выбрасывает исключение — raise ValueError( f"Could not load binding type class '{binding_type_class}'." )
128 Возвращает list(subsystem.get_custom_bindings_of_type(cls))
```

<a id="sym-2109320"></a>

## change_actor_template_class

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 132 · function

```
bool change_actor_template_class( binding: unreal.SequencerBindingProxy, actor_class: str, )
```

AST · строки 132–149

```
136 Операция — """Set the actor class for a spawnable or replaceable template.

    Args:
        binding: The spawnable/replaceable binding to modify.
        actor_class: Full class path of the new actor class.

    Returns:
        True if the class was changed successfully.
    """
145 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
146 Записывает в cls значение unreal.load_class(None, actor_class)
147 Если cls is None
148   Выбрасывает исключение — raise ValueError(f"Could not load actor class '{actor_class}'.")
149 Возвращает subsystem.change_actor_template_class(binding, cls)
```

<a id="sym-2109321"></a>

## save_default_spawnable_state

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/custom_bindings.py, строка 153 · function

```
bool save_default_spawnable_state( binding: unreal.SequencerBindingProxy, )
```

AST · строки 153–163

```
156 Операция — """Save the current state of a spawnable as its default.

    Args:
        binding: The spawnable binding to save defaults for.
    """
161 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
162 Вызывает subsystem.save_default_spawnable_state(binding)
163 Возвращает True
```

<a id="sym-2109322"></a>

## export_fbx

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/import_export.py, строка 18 · function

```
bool export_fbx( world: unreal.World, sequence: unreal.LevelSequence, bindings: list[unreal.SequencerBindingProxy], fbx_file_path: str, override_options: unreal.FbxExportOption | None = None )
```

AST · строки 18–50

```
25 Операция — """Export a level sequence to FBX.

    Args:
        world: The world context.
        sequence: The LevelSequence to export.
        bindings: The bindings to include in the export.
        fbx_file_path: The output FBX file path.
        override_options: Optional FBX export options.

    Returns:
        True if the export succeeded, False otherwise.
    """
37 Если not sequence
38   Выбрасывает исключение — raise ValueError("Sequence is None.")
39 Если not fbx_file_path
40   Выбрасывает исключение — raise ValueError("FBX file path is empty.")
42 Записывает в export_params значение unreal.SequencerExportFBXParams()
43 Записывает в export_params.world значение world
44 Записывает в export_params.sequence значение sequence
45 Записывает в export_params.bindings значение bindings
46 Записывает в export_params.fbx_file_name значение fbx_file_path
47 Если override_options
48   Записывает в export_params.override_options значение override_options
50 Возвращает unreal.SequencerTools.export_level_sequence_fbx(export_params)
```

<a id="sym-2109323"></a>

## import_fbx

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/import_export.py, строка 54 · function

```
bool import_fbx( world: unreal.World, sequence: unreal.LevelSequence, bindings: list[unreal.SequencerBindingProxy], import_settings: unreal.MovieSceneUserImportFBXSettings, fbx_file_path: str )
```

AST · строки 54–84

```
61 Операция — """Import FBX data into a level sequence.

    Args:
        world: The world context.
        sequence: The LevelSequence to import into.
        bindings: The bindings to apply the import to.
        import_settings: The FBX import settings.
        fbx_file_path: The input FBX file path.

    Returns:
        True if the import succeeded, False otherwise.
    """
73 Если not sequence
74   Выбрасывает исключение — raise ValueError("Sequence is None.")
75 Если not fbx_file_path
76   Выбрасывает исключение — raise ValueError("FBX file path is empty.")
78 Возвращает unreal.SequencerTools.import_level_sequence_fbx( world, sequence, bindings, import_settings, fbx_file_path )
```

<a id="sym-2109324"></a>

## export_anim_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/import_export.py, строка 88 · function

```
bool export_anim_sequence( world: unreal.World, sequence: unreal.LevelSequence, anim_sequence: unreal.AnimSequence, binding: unreal.SequencerBindingProxy, create_link: bool = False )
```

AST · строки 88–121

```
95 Операция — """Export animation from a sequence binding to an AnimSequence asset.

    Args:
        world: The world context.
        sequence: The source LevelSequence.
        anim_sequence: The destination AnimSequence asset.
        binding: The binding whose animation to export.
        create_link: Whether to create a link between the sequence and
            the exported AnimSequence.

    Returns:
        True if the export succeeded, False otherwise.
    """
108 Если not sequence
109   Выбрасывает исключение — raise ValueError("Sequence is None.")
110 Если not anim_sequence
111   Выбрасывает исключение — raise ValueError("AnimSequence is None.")
113 Записывает в export_option значение unreal.AnimSeqExportOption()
114 Возвращает unreal.SequencerTools.export_anim_sequence( world, sequence, anim_sequence, export_option, binding, create_link )
```

<a id="sym-2109325"></a>

## link_anim_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/import_export.py, строка 125 · function

```
bool link_anim_sequence( sequence: unreal.LevelSequence, anim_sequence: unreal.AnimSequence, binding: unreal.SequencerBindingProxy )
```

AST · строки 125–154

```
130 Операция — """Link an AnimSequence asset to a level sequence binding.

    When the sequence is modified, the linked AnimSequence can be
    automatically updated.

    Args:
        sequence: The LevelSequence to link from.
        anim_sequence: The AnimSequence to link to.
        binding: The binding to associate the link with.

    Returns:
        True on success. Returns False (via the tool_call decorator) if
        sequence or anim_sequence is None.
    """
144 Если not sequence
145   Выбрасывает исключение — raise ValueError("Sequence is None.")
146 Если not anim_sequence
147   Выбрасывает исключение — raise ValueError("AnimSequence is None.")
149 Вызывает unreal.SequencerTools.link_anim_sequence( sequence, anim_sequence, binding )
154 Возвращает True
```

<a id="sym-2109326"></a>

## get_linked_anim_sequences

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/import_export.py, строка 158 · function

```
list[str] get_linked_anim_sequences( sequence: unreal.LevelSequence, )
```

AST · строки 158–184

```
161 Операция — """Get content paths of all AnimSequences linked to a LevelSequence.

    Linked AnimSequences auto-update when the LevelSequence changes.
    They are created via export_anim_sequence with create_link=True.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        List of content paths (e.g. '/Game/Anim/Test_Anim') for each
        linked AnimSequence. Empty list if no links exist.
    """
173 Если not sequence
174   Выбрасывает исключение — raise ValueError("Sequence is None.")
175 Записывает в link значение unreal.SequencerTools.get_anim_sequence_link_from_level_sequence( sequence )
178 Если not link
179   Возвращает []
180 Записывает в paths значение []
181 Цикл — for entry in link.anim_sequence_links
182   Записывает в soft_path значение entry.path_to_anim_sequence
183   Вызывает paths.append(str(soft_path))
184 Возвращает paths
```

<a id="sym-2109327"></a>

## get_linked_level_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/import_export.py, строка 188 · function

```
str get_linked_level_sequence( anim_sequence: unreal.AnimSequence, )
```

AST · строки 188–207

```
191 Операция — """Get the content path of the LevelSequence linked to an AnimSequence.

    Args:
        anim_sequence: The AnimSequence to query.

    Returns:
        Content path of the linked LevelSequence, or empty string if
        no link exists.
    """
200 Если not anim_sequence
201   Выбрасывает исключение — raise ValueError("AnimSequence is None.")
202 Записывает в link значение unreal.SequencerTools.get_level_sequence_link_from_anim_sequence( anim_sequence )
205 Если not link
206   Возвращает ""
207 Возвращает str(link.path_to_level_sequence)
```

<a id="sym-2109328"></a>

## _json_safe_value

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 10 · function

```
_json_safe_value(value)
```

AST · строки 10–22

```
11 Операция — """Return value if it serializes natively via json.dumps, else str(value).

    Channel get_value() returns native Python types for the common channel
    kinds (float, bool, int, str) which JSON can handle directly. Exotic
    types (unreal structs, enums, etc.) fall back to repr-via-str so the
    payload stays serializable.
    """
18 Защищённый блок — try
19   Вызывает json.dumps(value)
20   Возвращает value
21   Обработчик исключения — except (TypeError, ValueError)
22     Возвращает str(value)
```

<a id="sym-2109329"></a>

## _find_channel

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 37 · function

```
_find_channel(section, channel_name)
```

AST · строки 37–43

```
38 Цикл — for ch in section.get_all_channels()
39   Если ch.channel_name == channel_name
40     Возвращает ch
41 Выбрасывает исключение — raise ValueError( f"Channel '{channel_name}' not found on section." )
```

<a id="sym-2109330"></a>

## get_channel_names

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 47 · function

```
list[str] get_channel_names( section: unreal.MovieSceneSection )
```

AST · строки 47–63

```
50 Операция — """Get the names of all channels on a section.

    For example, a 3D Transform section has channels named
    'Location.X', 'Location.Y', 'Location.Z', 'Rotation.X', etc.

    Args:
        section: The section to query.

    Returns:
        List of channel name strings.
    """
61 Если not section
62   Выбрасывает исключение — raise ValueError("Section is None.")
63 Возвращает [ch.channel_name for ch in section.get_all_channels()]
```

<a id="sym-2109331"></a>

## add_key_float

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 67 · function

```
bool add_key_float( section: unreal.MovieSceneSection, channel_name: str, frame: int, value: float, interpolation: str = "", )
```

AST · строки 67–101

```
74 Операция — """Add a float key to a channel on a section.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel (e.g. 'Location.X').
        frame: The frame number for the key.
        value: The float value.
        interpolation: Key interpolation mode as a string:
            "cubic", "linear", "constant", "break", or "" for default (smart auto).

    Returns:
        True when the key was added successfully.
    """
87 Если not section
88   Выбрасывает исключение — raise ValueError("Section is None.")
89 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
90 Записывает в time значение unreal.FrameNumber(value=int(frame))
91 Записывает в interp_map значение { "auto": unreal.MovieSceneKeyInterpolation.AUTO, "user": unreal.MovieSceneKeyInterpolation.USER, "linear": unreal.MovieSceneKeyInterpolation.LINEAR, "constant": unreal.MovieSceneKeyInterpolation.CONSTANT, "break": unreal.MovieSceneKeyInterpolation.BREAK, "cubic": unreal.MovieSceneKeyInterpolation.AUTO, # legacy alias }
99 Записывает в interp значение interp_map.get(interpolation.lower(), unreal.MovieSceneKeyInterpolation.SMART_AUTO) if interpolation else unreal.MovieSceneKeyInterpolation.SMART_AUTO
100 Вызывает channel.add_key(time=time, new_value=float(value), interpolation=interp)
101 Возвращает True
```

<a id="sym-2109332"></a>

## add_key_bool

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 105 · function

```
bool add_key_bool( section: unreal.MovieSceneSection, channel_name: str, frame: int, value: bool )
```

AST · строки 105–127

```
111 Операция — """Add a bool key to a channel on a section.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.
        frame: The frame number for the key.
        value: The bool value.

    Returns:
        True when the key was added successfully.
    """
122 Если not section
123   Выбрасывает исключение — raise ValueError("Section is None.")
124 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
125 Записывает в time значение unreal.FrameNumber(value=int(frame))
126 Вызывает channel.add_key(time=time, new_value=bool(value))
127 Возвращает True
```

<a id="sym-2109333"></a>

## add_key_integer

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 131 · function

```
bool add_key_integer( section: unreal.MovieSceneSection, channel_name: str, frame: int, value: int )
```

AST · строки 131–153

```
137 Операция — """Add an integer key to a channel on a section.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.
        frame: The frame number for the key.
        value: The integer value.

    Returns:
        True when the key was added successfully.
    """
148 Если not section
149   Выбрасывает исключение — raise ValueError("Section is None.")
150 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
151 Записывает в time значение unreal.FrameNumber(value=int(frame))
152 Вызывает channel.add_key(time=time, new_value=int(value))
153 Возвращает True
```

<a id="sym-2109334"></a>

## add_key_string

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 157 · function

```
bool add_key_string( section: unreal.MovieSceneSection, channel_name: str, frame: int, value: str )
```

AST · строки 157–179

```
163 Операция — """Add a string key to a channel on a section.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.
        frame: The frame number for the key.
        value: The string value.

    Returns:
        True when the key was added successfully.
    """
174 Если not section
175   Выбрасывает исключение — raise ValueError("Section is None.")
176 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
177 Записывает в time значение unreal.FrameNumber(value=int(frame))
178 Вызывает channel.add_key(time=time, new_value=str(value))
179 Возвращает True
```

<a id="sym-2109335"></a>

## get_keys

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 183 · function

```
str get_keys( section: unreal.MovieSceneSection, channel_name: str )
```

AST · строки 183–215

```
187 Операция — """Get all keys on a channel, returned as a JSON array.

    Each key entry includes its frame number and value.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.

    Returns:
        JSON string with a list of key objects, each with 'frame'
        and 'value' fields. For numeric channels the value is a
        native JSON number; for exotic channel types that don't
        round-trip through JSON natively, the value is stringified.
    """
202 Если not section
203   Выбрасывает исключение — raise ValueError("Section is None.")
204 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
205 Записывает в keys значение list(channel.get_keys())
206 Записывает в result значение [ { "frame": key.get_time( time_unit=unreal.MovieSceneTimeUnit.DISPLAY_RATE ).frame_number.value, "value": _json_safe_value(key.get_value()), } for key in keys ]
215 Возвращает json.dumps(result)
```

<a id="sym-2109336"></a>

## remove_key_at_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 219 · function

```
bool remove_key_at_frame( section: unreal.MovieSceneSection, channel_name: str, frame: int )
```

AST · строки 219–242

```
224 Операция — """Remove a key at a specific frame from a channel.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.
        frame: The frame number of the key to remove.

    Returns:
        True if a key was found and removed, False if no key at that frame.
    """
234 Если not section
235   Выбрасывает исключение — raise ValueError("Section is None.")
236 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
237 Цикл — for key in channel.get_keys()
238   Записывает в time значение key.get_time(time_unit=unreal.MovieSceneTimeUnit.DISPLAY_RATE)
239   Если time.frame_number.value == frame
240     Вызывает channel.remove_key(key)
241     Возвращает True
242 Возвращает False
```

<a id="sym-2109337"></a>

## set_default_value

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 246 · function

```
bool set_default_value( section: unreal.MovieSceneSection, channel_name: str, value: float )
```

AST · строки 246–262

```
251 Операция — """Set the default value of a channel.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.
        value: The default value.
    """
258 Если not section
259   Выбрасывает исключение — raise ValueError("Section is None.")
260 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
261 Вызывает channel.set_default(value)
262 Возвращает True
```

<a id="sym-2109338"></a>

## get_default_value

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 266 · function

```
float get_default_value( section: unreal.MovieSceneSection, channel_name: str )
```

AST · строки 266–282

```
270 Операция — """Get the default value of a float channel.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.

    Returns:
        The default value of the channel.
    """
279 Если not section
280   Выбрасывает исключение — raise ValueError("Section is None.")
281 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
282 Возвращает channel.get_default()
```

<a id="sym-2109339"></a>

## get_selected_channels

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 288 · function

```
list[unreal.SequencerChannelProxy] get_selected_channels()
```

AST · строки 288–296

```
289 Операция — """Get the currently selected channels in the Sequencer editor.

    Returns:
        List of selected SequencerChannelProxy objects.
    """
294 Возвращает list( unreal.LevelSequenceEditorBlueprintLibrary.get_selected_channels() )
```

<a id="sym-2109340"></a>

## select_channels

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 300 · function

```
bool select_channels(channels: list[unreal.SequencerChannelProxy])
```

AST · строки 300–307

```
301 Операция — """Set the channel selection in the Sequencer editor.

    Args:
        channels: List of SequencerChannelProxy objects to select.
    """
306 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.select_channels(channels)
307 Возвращает True
```

<a id="sym-2109341"></a>

## open_curve_editor

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 313 · function

```
bool open_curve_editor()
```

AST · строки 313–317

```
314 Операция — """Open the Sequencer Curve Editor panel."""
315 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
316 Вызывает subsystem.get_curve_editor().open_curve_editor()
317 Возвращает True
```

<a id="sym-2109342"></a>

## close_curve_editor

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 321 · function

```
bool close_curve_editor()
```

AST · строки 321–325

```
322 Операция — """Close the Sequencer Curve Editor panel."""
323 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
324 Вызывает subsystem.get_curve_editor().close_curve_editor()
325 Возвращает True
```

<a id="sym-2109343"></a>

## is_curve_editor_open

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 329 · function

```
bool is_curve_editor_open()
```

AST · строки 329–336

```
330 Операция — """Check whether the Curve Editor panel is currently open.

    Returns:
        True if the Curve Editor is open.
    """
335 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
336 Возвращает subsystem.get_curve_editor().is_curve_editor_open()
```

<a id="sym-2109344"></a>

## get_selected_key_channels

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 340 · function

```
list[unreal.SequencerChannelProxy] get_selected_key_channels()
```

AST · строки 340–347

```
341 Операция — """Get channels that have selected keys in the Curve Editor.

    Returns:
        List of SequencerChannelProxy objects with selected keys.
    """
346 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
347 Возвращает list(subsystem.get_curve_editor().get_channels_with_selected_keys())
```

<a id="sym-2109345"></a>

## get_curve_editor_selected_keys

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 351 · function

```
list[int] get_curve_editor_selected_keys(channel: unreal.SequencerChannelProxy)
```

AST · строки 351–361

```
352 Операция — """Get selected key indices for a channel in the Curve Editor.

    Args:
        channel: The channel proxy to query.

    Returns:
        List of integer key indices that are selected.
    """
360 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
361 Возвращает list(subsystem.get_curve_editor().get_selected_keys(channel))
```

<a id="sym-2109346"></a>

## curve_editor_select_keys

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 365 · function

```
bool curve_editor_select_keys(channel: unreal.SequencerChannelProxy, indices: list[int])
```

AST · строки 365–374

```
366 Операция — """Select keys by index in the Curve Editor.

    Args:
        channel: The channel proxy containing the keys.
        indices: List of integer key indices to select.
    """
372 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
373 Вызывает subsystem.get_curve_editor().select_keys(channel, indices)
374 Возвращает True
```

<a id="sym-2109347"></a>

## curve_editor_empty_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 378 · function

```
bool curve_editor_empty_selection()
```

AST · строки 378–382

```
379 Операция — """Clear all key selection in the Curve Editor."""
380 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
381 Вызывает subsystem.get_curve_editor().empty_selection()
382 Возвращает True
```

<a id="sym-2109348"></a>

## show_curve

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 386 · function

```
bool show_curve(channel: unreal.SequencerChannelProxy, show: bool)
```

AST · строки 386–395

```
387 Операция — """Show or hide a curve in the Curve Editor.

    Args:
        channel: The channel proxy for the curve.
        show: True to show, False to hide.
    """
393 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
394 Вызывает subsystem.get_curve_editor().show_curve(channel, show)
395 Возвращает True
```

<a id="sym-2109349"></a>

## is_curve_shown

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 399 · function

```
bool is_curve_shown(channel: unreal.SequencerChannelProxy)
```

AST · строки 399–409

```
400 Операция — """Check if a curve is visible in the Curve Editor.

    Args:
        channel: The channel proxy to check.

    Returns:
        True if the curve is displayed.
    """
408 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
409 Возвращает subsystem.get_curve_editor().is_curve_shown(channel)
```

<a id="sym-2109350"></a>

## bake_channel_keys

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 413 · function

```
list[float] bake_channel_keys( section: unreal.MovieSceneSection, channel_name: str, start_frame: int, end_frame: int, )
```

AST · строки 413–442

```
419 Операция — """Bake a channel's values over a frame range.

    Evaluates the channel curve at every frame in the range and
    returns the computed values. Useful for extracting animation
    data or verifying interpolation results.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel (e.g. 'Location.X').
        start_frame: Start of the evaluation range.
        end_frame: End of the evaluation range.

    Returns:
        List of float values, one per frame in the range.
    """
434 Если not section
435   Выбрасывает исключение — raise ValueError("Section is None.")
436 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
437 Записывает в sequence значение unreal.LevelSequenceEditorBlueprintLibrary.get_current_level_sequence()
438 Записывает в frame_rate значение sequence.get_display_rate()
439 Записывает в script_range значение unreal.SequencerScriptingRange()
440 Вызывает script_range.set_start_frame(start_frame)
441 Вызывает script_range.set_end_frame(end_frame)
442 Возвращает list(channel.evaluate_keys(script_range, frame_rate))
```

<a id="sym-2109351"></a>

## get_keys_by_index

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/keyframing.py, строка 446 · function

```
str get_keys_by_index( section: unreal.MovieSceneSection, channel_name: str, indices: list[int], )
```

AST · строки 446–485

```
451 Операция — """Get specific keys on a channel by their indices, returned as JSON.

    Useful for resolving the keys behind a Curve Editor selection,
    which provides indices rather than key objects.

    Args:
        section: The section containing the channel.
        channel_name: Name of the channel.
        indices: Key indices to look up (0-based).

    Returns:
        JSON string with a list of key objects, each with 'frame',
        'value', and 'index' fields. An entry is emitted for EVERY
        requested index in the input order; out-of-range indices are
        reported with 'frame': None and 'value': None so callers can
        correlate results with the request. Value uses a native JSON
        number for numeric channels and a string for exotic types.
    """
469 Если not section
470   Выбрасывает исключение — raise ValueError("Section is None.")
471 Записывает в channel значение SequencerKeyframingTools._find_channel(section, channel_name)
472 Записывает в request_indices значение [int(i) for i in indices]
473 Записывает в keys значение list(channel.get_keys_by_index(request_indices))
474 Записывает в result значение []
475 Цикл — for i, key in zip(request_indices, keys)
476   Если key is None
477     Вызывает result.append({"index": i, "frame": None, "value": None})
478     Переходит к следующей итерации — continue
479   Записывает в time значение key.get_time(time_unit=unreal.MovieSceneTimeUnit.DISPLAY_RATE)
480   Вызывает result.append({ "index": i, "frame": time.frame_number.value, "value": _json_safe_value(key.get_value()), })
485 Возвращает json.dumps(result)
```

<a id="sym-2109352"></a>

## get_outliner_tree

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 21 · function

```
str get_outliner_tree()
```

AST · строки 21–51

```
22 Операция — """Get a full snapshot of the Sequencer outliner tree.

    Builds a recursive tree structure from the outliner root nodes.
    Useful for testing and UI verification.

    Returns:
        JSON string encoding a list of objects, each with 'label',
        'type', and 'children' (a recursive list of the same structure).
    """
31 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
32 Записывает в scripting_layer значение subsystem.get_scripting_layer()
33 Записывает в outliner значение scripting_layer.get_outliner()
35 Записывает в root_node значение outliner.get_root_node()
36 Записывает в root_nodes значение [root_node] if root_node else []
38 Вложенное определение — def _build_tree(nodes):
51 Возвращает json.dumps(_build_tree(root_nodes))
```

<a id="sym-2109353"></a>

## get_outliner_tree::_build_tree

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 38 · function

```
get_outliner_tree::_build_tree(nodes)
```

AST · строки 38–48

```
39 Записывает в result значение []
40 Цикл — for node in nodes
41   Записывает в children значение list(outliner.get_children(node))
42   Записывает в entry значение { "label": node.get_label(), "type": str(node.type), "children": _build_tree(children), }
47   Вызывает result.append(entry)
48 Возвращает result
```

<a id="sym-2109354"></a>

## get_outliner_children

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 55 · function

```
list[unreal.SequencerViewModelScriptingStruct] get_outliner_children( node: unreal.SequencerViewModelScriptingStruct, type_filter: str | None = None )
```

AST · строки 55–75

```
59 Операция — """Get child nodes of an outliner node.

    Args:
        node: The parent outliner node.
        type_filter: Optional node type name to filter by (e.g. "Track").

    Returns:
        List of child SequencerViewModelScriptingStruct objects.
    """
68 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
69 Записывает в scripting_layer значение subsystem.get_scripting_layer()
70 Записывает в outliner значение scripting_layer.get_outliner()
72 Записывает в children значение list(outliner.get_children(node))
73 Если type_filter
74   Записывает в children значение [c for c in children if str(c.type) == type_filter]
75 Возвращает children
```

<a id="sym-2109355"></a>

## get_outliner_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 79 · function

```
list[unreal.SequencerViewModelScriptingStruct] get_outliner_selection()
```

AST · строки 79–88

```
80 Операция — """Get the currently selected nodes in the outliner.

    Returns:
        List of selected SequencerViewModelScriptingStruct objects.
    """
85 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
86 Записывает в scripting_layer значение subsystem.get_scripting_layer()
87 Записывает в outliner значение scripting_layer.get_outliner()
88 Возвращает list(outliner.get_selection())
```

<a id="sym-2109356"></a>

## set_outliner_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 92 · function

```
bool set_outliner_selection( nodes: list[unreal.SequencerViewModelScriptingStruct] )
```

AST · строки 92–104

```
95 Операция — """Set the outliner selection.

    Args:
        nodes: The nodes to select.
    """
100 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
101 Записывает в scripting_layer значение subsystem.get_scripting_layer()
102 Записывает в outliner значение scripting_layer.get_outliner()
103 Вызывает outliner.set_selection(nodes)
104 Возвращает True
```

<a id="sym-2109357"></a>

## get_node_label

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 108 · function

```
str get_node_label( node: unreal.SequencerViewModelScriptingStruct )
```

AST · строки 108–119

```
111 Операция — """Get the display label of an outliner node.

    Args:
        node: The outliner node to query.

    Returns:
        The node's display label text.
    """
119 Возвращает node.get_label()
```

<a id="sym-2109358"></a>

## set_node_expanded

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 123 · function

```
bool set_node_expanded( nodes: list[unreal.SequencerViewModelScriptingStruct], expanded: bool )
```

AST · строки 123–137

```
127 Операция — """Expand or collapse outliner nodes.

    Args:
        nodes: The nodes to expand or collapse.
        expanded: True to expand, False to collapse.
    """
133 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
134 Записывает в scripting_layer значение subsystem.get_scripting_layer()
135 Записывает в outliner значение scripting_layer.get_outliner()
136 Вызывает outliner.set_expansion(nodes, expanded)
137 Возвращает True
```

<a id="sym-2109359"></a>

## is_node_expanded

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 141 · function

```
bool is_node_expanded( node: unreal.SequencerViewModelScriptingStruct )
```

AST · строки 141–155

```
144 Операция — """Check whether an outliner node is expanded.

    Args:
        node: The outliner node to query.

    Returns:
        True if expanded, False if collapsed.
    """
152 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
153 Записывает в scripting_layer значение subsystem.get_scripting_layer()
154 Записывает в outliner значение scripting_layer.get_outliner()
155 Возвращает outliner.is_expanded(node)
```

<a id="sym-2109360"></a>

## set_node_muted

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 159 · function

```
bool set_node_muted( nodes: list[unreal.SequencerViewModelScriptingStruct], muted: bool )
```

AST · строки 159–173

```
163 Операция — """Mute or unmute outliner nodes.

    Args:
        nodes: The nodes to mute or unmute.
        muted: True to mute, False to unmute.
    """
169 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
170 Записывает в scripting_layer значение subsystem.get_scripting_layer()
171 Записывает в outliner значение scripting_layer.get_outliner()
172 Вызывает outliner.set_mute_nodes(nodes, muted)
173 Возвращает True
```

<a id="sym-2109361"></a>

## set_node_solo

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 177 · function

```
bool set_node_solo( nodes: list[unreal.SequencerViewModelScriptingStruct], soloed: bool )
```

AST · строки 177–191

```
181 Операция — """Solo or unsolo outliner nodes.

    Args:
        nodes: The nodes to solo or unsolo.
        soloed: True to solo, False to unsolo.
    """
187 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
188 Записывает в scripting_layer значение subsystem.get_scripting_layer()
189 Записывает в outliner значение scripting_layer.get_outliner()
190 Вызывает outliner.set_solo_nodes(nodes, soloed)
191 Возвращает True
```

<a id="sym-2109362"></a>

## get_muted_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 195 · function

```
list[unreal.SequencerViewModelScriptingStruct] get_muted_nodes()
```

AST · строки 195–204

```
196 Операция — """Get the currently muted outliner nodes.

    Returns:
        List of muted nodes.
    """
201 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
202 Записывает в scripting_layer значение subsystem.get_scripting_layer()
203 Записывает в outliner значение scripting_layer.get_outliner()
204 Возвращает list(outliner.get_mute_nodes())
```

<a id="sym-2109363"></a>

## get_soloed_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 208 · function

```
list[unreal.SequencerViewModelScriptingStruct] get_soloed_nodes()
```

AST · строки 208–217

```
209 Операция — """Get the currently soloed outliner nodes.

    Returns:
        List of soloed nodes.
    """
214 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
215 Записывает в scripting_layer значение subsystem.get_scripting_layer()
216 Записывает в outliner значение scripting_layer.get_outliner()
217 Возвращает list(outliner.get_solo_nodes())
```

<a id="sym-2109364"></a>

## set_node_deactivated

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 221 · function

```
bool set_node_deactivated( nodes: list[unreal.SequencerViewModelScriptingStruct], deactivated: bool )
```

AST · строки 221–234

```
225 Операция — """Deactivate or reactivate outliner nodes.

    Args:
        nodes: List of outliner nodes to modify.
        deactivated: True to deactivate, False to reactivate.
    """
231 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
232 Записывает в outliner значение subsystem.get_scripting_layer().get_outliner()
233 Вызывает outliner.set_deactivated_nodes(nodes, deactivated)
234 Возвращает True
```

<a id="sym-2109365"></a>

## get_deactivated_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 238 · function

```
list[unreal.SequencerViewModelScriptingStruct] get_deactivated_nodes()
```

AST · строки 238–246

```
239 Операция — """Get the currently deactivated outliner nodes.

    Returns:
        List of deactivated nodes.
    """
244 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
245 Записывает в outliner значение subsystem.get_scripting_layer().get_outliner()
246 Возвращает list(outliner.get_deactivated_nodes())
```

<a id="sym-2109366"></a>

## set_node_locked

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 250 · function

```
bool set_node_locked( nodes: list[unreal.SequencerViewModelScriptingStruct], locked: bool )
```

AST · строки 250–263

```
254 Операция — """Lock or unlock outliner nodes for editing.

    Args:
        nodes: List of outliner nodes to modify.
        locked: True to lock, False to unlock.
    """
260 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
261 Записывает в outliner значение subsystem.get_scripting_layer().get_outliner()
262 Вызывает outliner.set_locked_nodes(nodes, locked)
263 Возвращает True
```

<a id="sym-2109367"></a>

## get_locked_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 267 · function

```
list[unreal.SequencerViewModelScriptingStruct] get_locked_nodes()
```

AST · строки 267–275

```
268 Операция — """Get the currently locked outliner nodes.

    Returns:
        List of locked nodes.
    """
273 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
274 Записывает в outliner значение subsystem.get_scripting_layer().get_outliner()
275 Возвращает list(outliner.get_locked_nodes())
```

<a id="sym-2109368"></a>

## set_node_pinned

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 279 · function

```
bool set_node_pinned( nodes: list[unreal.SequencerViewModelScriptingStruct], pinned: bool )
```

AST · строки 279–292

```
283 Операция — """Pin or unpin outliner nodes.

    Args:
        nodes: List of outliner nodes to modify.
        pinned: True to pin, False to unpin.
    """
289 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
290 Записывает в outliner значение subsystem.get_scripting_layer().get_outliner()
291 Вызывает outliner.set_pinned_nodes(nodes, pinned)
292 Возвращает True
```

<a id="sym-2109369"></a>

## get_pinned_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 296 · function

```
list[unreal.SequencerViewModelScriptingStruct] get_pinned_nodes()
```

AST · строки 296–304

```
297 Операция — """Get the currently pinned outliner nodes.

    Returns:
        List of pinned nodes.
    """
302 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
303 Записывает в outliner значение subsystem.get_scripting_layer().get_outliner()
304 Возвращает list(outliner.get_pinned_nodes())
```

<a id="sym-2109370"></a>

## get_sections_for_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/outliner.py, строка 308 · function

```
list[unreal.MovieSceneSection] get_sections_for_nodes( nodes: list[unreal.SequencerViewModelScriptingStruct] )
```

AST · строки 308–330

```
311 Операция — """Get sections associated with the given outliner nodes.

    Args:
        nodes: The outliner nodes to query.

    Returns:
        List of MovieSceneSection objects associated with the nodes.
    """
319 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
320 Записывает в outliner значение subsystem.get_scripting_layer().get_outliner()
322 Записывает в old_selection значение list(outliner.get_selection())
323 Защищённый блок — try
324   Вызывает outliner.set_selection(nodes)
325   Записывает в sections значение list( unreal.LevelSequenceEditorBlueprintLibrary.get_selected_sections() )
328 finally
329   Вызывает outliner.set_selection(old_selection)
330 Возвращает sections
```

<a id="sym-2109371"></a>

## create_level_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 27 · function

```
unreal.LevelSequence create_level_sequence(package_path: str, asset_name: str)
```

AST · строки 27–54

```
28 Операция — """Create a new Level Sequence asset.

    If an asset already exists at the given path, it will be deleted
    first to avoid triggering a modal overwrite dialog.

    Args:
        package_path: The content browser folder path (e.g. '/Game/Cinematics').
        asset_name: The name for the new sequence asset.

    Returns:
        The newly created LevelSequence asset.
    """
40 Если not package_path
41   Выбрасывает исключение — raise ValueError("Package path is empty.")
42 Если not asset_name
43   Выбрасывает исключение — raise ValueError("Asset name is empty.")
44 Записывает в full_path значение f"{package_path}/{asset_name}"
45 Если unreal.EditorAssetLibrary.does_asset_exist(full_path)
46   Вызывает unreal.EditorAssetLibrary.delete_asset(full_path)
47 Записывает в factory значение unreal.LevelSequenceFactoryNew()
48 Записывает в asset_tools значение unreal.AssetToolsHelpers.get_asset_tools()
49 Записывает в sequence значение asset_tools.create_asset(asset_name, package_path, unreal.LevelSequence, factory)
50 Если not sequence
51   Выбрасывает исключение — raise ValueError( f"Failed to create Level Sequence '{asset_name}' at '{package_path}'." )
54 Возвращает sequence
```

<a id="sym-2109372"></a>

## get_current_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 58 · function

```
unreal.LevelSequence get_current_sequence()
```

AST · строки 58–64

```
59 Операция — """Get the root level sequence currently open in the Sequencer editor.

    Returns:
        The root LevelSequence asset, or None if no sequence is open.
    """
64 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.get_current_level_sequence()
```

<a id="sym-2109373"></a>

## get_focused_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 68 · function

```
unreal.LevelSequence get_focused_sequence()
```

AST · строки 68–77

```
69 Операция — """Get the currently focused level sequence in the hierarchy.

    When navigated into a sub-sequence, this returns the sub-sequence
    rather than the root sequence.

    Returns:
        The focused LevelSequence asset, or None if no sequence is open.
    """
77 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.get_focused_level_sequence()
```

<a id="sym-2109374"></a>

## open_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 81 · function

```
bool open_sequence(sequence: unreal.LevelSequence)
```

AST · строки 81–90

```
82 Операция — """Open a level sequence asset in the Sequencer editor.

    Args:
        sequence: The LevelSequence asset to open.
    """
87 Если not sequence
88   Выбрасывает исключение — raise ValueError("Cannot open a None sequence.")
89 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.open_level_sequence(sequence)
90 Возвращает True
```

<a id="sym-2109375"></a>

## close_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 94 · function

```
bool close_sequence()
```

AST · строки 94–97

```
95 Операция — """Close the currently open level sequence editor."""
96 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.close_level_sequence()
97 Возвращает True
```

<a id="sym-2109376"></a>

## refresh_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 101 · function

```
bool refresh_sequence()
```

AST · строки 101–104

```
102 Операция — """Force refresh the Sequencer editor UI on the next tick."""
103 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.refresh_current_level_sequence()
104 Возвращает True
```

<a id="sym-2109377"></a>

## play

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 110 · function

```
bool play()
```

AST · строки 110–113

```
111 Операция — """Start playback of the current sequence."""
112 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.play()
113 Возвращает True
```

<a id="sym-2109378"></a>

## pause

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 117 · function

```
bool pause()
```

AST · строки 117–120

```
118 Операция — """Pause playback of the current sequence."""
119 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.pause()
120 Возвращает True
```

<a id="sym-2109379"></a>

## is_playing

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 124 · function

```
bool is_playing()
```

AST · строки 124–130

```
125 Операция — """Check whether the sequence is currently playing.

    Returns:
        True if the sequence is playing, False otherwise.
    """
130 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.is_playing()
```

<a id="sym-2109380"></a>

## set_playhead_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 134 · function

```
bool set_playhead_frame(frame: int)
```

AST · строки 134–145

```
135 Операция — """Set the playhead position in display rate frames.

    Args:
        frame: The frame number to move the playhead to.
    """
140 Записывает в params значение unreal.MovieSceneSequencePlaybackParams()
141 Записывает в params.frame значение unreal.FrameTime( frame_number=unreal.FrameNumber(value=frame) )
144 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_global_position(params)
145 Возвращает True
```

<a id="sym-2109381"></a>

## get_playhead_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 149 · function

```
int get_playhead_frame()
```

AST · строки 149–156

```
150 Операция — """Get the current playhead position in display rate frames.

    Returns:
        The current playhead frame number.
    """
155 Записывает в params значение unreal.LevelSequenceEditorBlueprintLibrary.get_global_position()
156 Возвращает params.frame.frame_number.value
```

<a id="sym-2109382"></a>

## set_playback_speed

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 160 · function

```
bool set_playback_speed(speed: float)
```

AST · строки 160–169

```
161 Операция — """Set the playback speed multiplier.

    Args:
        speed: The speed multiplier (e.g. 1.0 for normal, 2.0 for double).
    """
166 Если speed <= 0.0
167   Выбрасывает исключение — raise ValueError(f"Playback speed must be positive, got {speed}.")
168 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_playback_speed(speed)
169 Возвращает True
```

<a id="sym-2109383"></a>

## get_playback_speed

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 173 · function

```
float get_playback_speed()
```

AST · строки 173–179

```
174 Операция — """Get the current playback speed multiplier.

    Returns:
        The current speed multiplier.
    """
179 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.get_playback_speed()
```

<a id="sym-2109384"></a>

## set_loop_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 183 · function

```
bool set_loop_mode(loop: bool)
```

AST · строки 183–191

```
184 Операция — """Enable or disable loop playback.

    Args:
        loop: True to enable looping, False to disable.
    """
189 Записывает в mode значение unreal.SequencerLoopMode.SLM_LOOP if loop else unreal.SequencerLoopMode.SLM_NO_LOOP
190 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_loop_mode(mode)
191 Возвращает True
```

<a id="sym-2109385"></a>

## get_loop_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 195 · function

```
bool get_loop_mode()
```

AST · строки 195–202

```
196 Операция — """Get the current loop playback mode.

    Returns:
        True if looping is enabled, False otherwise.
    """
201 Записывает в mode значение unreal.LevelSequenceEditorBlueprintLibrary.get_loop_mode()
202 Возвращает mode != unreal.SequencerLoopMode.SLM_NO_LOOP
```

<a id="sym-2109386"></a>

## get_display_rate

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 208 · function

```
unreal.FrameRate get_display_rate(sequence: unreal.LevelSequence)
```

AST · строки 208–219

```
209 Операция — """Get the display frame rate of a sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        The display FrameRate.
    """
217 Если not sequence
218   Выбрасывает исключение — raise ValueError("Sequence is None.")
219 Возвращает sequence.get_display_rate()
```

<a id="sym-2109387"></a>

## set_display_rate

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 223 · function

```
bool set_display_rate( sequence: unreal.LevelSequence, numerator: int, denominator: int = 1 )
```

AST · строки 223–243

```
228 Операция — """Set the display frame rate of a sequence.

    Args:
        sequence: The LevelSequence to modify.
        numerator: Frame rate numerator (e.g. 30 for 30fps).
        denominator: Frame rate denominator (default 1).
    """
235 Если not sequence
236   Выбрасывает исключение — raise ValueError("Sequence is None.")
237 Если numerator <= 0 or denominator <= 0
238   Выбрасывает исключение — raise ValueError( f"Frame rate must be positive, got {numerator}/{denominator}." )
241 Записывает в rate значение unreal.FrameRate(numerator=numerator, denominator=denominator)
242 Вызывает sequence.set_display_rate(rate)
243 Возвращает True
```

<a id="sym-2109388"></a>

## get_playback_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 247 · function

```
str get_playback_range(sequence: unreal.LevelSequence)
```

AST · строки 247–261

```
248 Операция — """Get the playback start and end frames of a sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        JSON string with 'start' and 'end' integer frame numbers.
    """
257 Если not sequence
258   Выбрасывает исключение — raise ValueError("Sequence is None.")
259 Записывает в start значение sequence.get_playback_start()
260 Записывает в end значение sequence.get_playback_end()
261 Возвращает json.dumps({"start": start, "end": end})
```

<a id="sym-2109389"></a>

## set_playback_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 265 · function

```
bool set_playback_range( sequence: unreal.LevelSequence, start_frame: int, end_frame: int )
```

AST · строки 265–286

```
270 Операция — """Set the playback start and end frames of a sequence.

    Args:
        sequence: The LevelSequence to modify.
        start_frame: The start frame.
        end_frame: The end frame.
    """
277 Если not sequence
278   Выбрасывает исключение — raise ValueError("Sequence is None.")
279 Если start_frame >= end_frame
280   Выбрасывает исключение — raise ValueError( f"Start frame ({start_frame}) must be less than end frame " f"({end_frame})." )
284 Вызывает sequence.set_playback_start(start_frame)
285 Вызывает sequence.set_playback_end(end_frame)
286 Возвращает True
```

<a id="sym-2109390"></a>

## set_view_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 290 · function

```
bool set_view_range( sequence: unreal.LevelSequence, start_seconds: float, end_seconds: float )
```

AST · строки 290–306

```
295 Операция — """Set the visible time range in the Sequencer timeline.

    Args:
        sequence: The LevelSequence to modify.
        start_seconds: The visible range start in seconds.
        end_seconds: The visible range end in seconds.
    """
302 Если not sequence
303   Выбрасывает исключение — raise ValueError("Sequence is None.")
304 Вызывает sequence.set_view_range_start(start_seconds)
305 Вызывает sequence.set_view_range_end(end_seconds)
306 Возвращает True
```

<a id="sym-2109391"></a>

## get_view_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 310 · function

```
str get_view_range(sequence: unreal.LevelSequence)
```

AST · строки 310–325

```
311 Операция — """Get the visible time range in the Sequencer timeline.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        JSON string with 'start' and 'end' in seconds.
    """
320 Если not sequence
321   Выбрасывает исключение — raise ValueError("Sequence is None.")
322 Возвращает json.dumps({ "start": sequence.get_view_range_start(), "end": sequence.get_view_range_end(), })
```

<a id="sym-2109392"></a>

## set_work_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 329 · function

```
bool set_work_range( sequence: unreal.LevelSequence, start_seconds: float, end_seconds: float )
```

AST · строки 329–345

```
334 Операция — """Set the work range of the sequence.

    Args:
        sequence: The LevelSequence to modify.
        start_seconds: The work range start in seconds.
        end_seconds: The work range end in seconds.
    """
341 Если not sequence
342   Выбрасывает исключение — raise ValueError("Sequence is None.")
343 Вызывает sequence.set_work_range_start(start_seconds)
344 Вызывает sequence.set_work_range_end(end_seconds)
345 Возвращает True
```

<a id="sym-2109393"></a>

## get_work_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 349 · function

```
str get_work_range(sequence: unreal.LevelSequence)
```

AST · строки 349–364

```
350 Операция — """Get the work range of the sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        JSON string with 'start' and 'end' in seconds.
    """
359 Если not sequence
360   Выбрасывает исключение — raise ValueError("Sequence is None.")
361 Возвращает json.dumps({ "start": sequence.get_work_range_start(), "end": sequence.get_work_range_end(), })
```

<a id="sym-2109394"></a>

## add_marked_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 368 · function

```
int add_marked_frame( sequence: unreal.LevelSequence, frame: int )
```

AST · строки 368–385

```
372 Операция — """Add a marked frame (bookmark) to the sequence.

    Args:
        sequence: The LevelSequence to modify.
        frame: The frame number to mark.

    Returns:
        The index of the newly added marked frame.
    """
381 Если not sequence
382   Выбрасывает исключение — raise ValueError("Sequence is None.")
383 Записывает в marked_frame значение unreal.MovieSceneMarkedFrame()
384 Записывает в marked_frame.frame_number значение unreal.FrameNumber(value=frame)
385 Возвращает sequence.add_marked_frame(marked_frame)
```

<a id="sym-2109395"></a>

## get_marked_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 389 · function

```
list[unreal.MovieSceneMarkedFrame] get_marked_frames( sequence: unreal.LevelSequence )
```

AST · строки 389–402

```
392 Операция — """Get all marked frames (bookmarks) in the sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        List of MovieSceneMarkedFrame objects.
    """
400 Если not sequence
401   Выбрасывает исключение — raise ValueError("Sequence is None.")
402 Возвращает list(sequence.get_marked_frames())
```

<a id="sym-2109396"></a>

## delete_marked_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 406 · function

```
bool delete_marked_frame( sequence: unreal.LevelSequence, index: int )
```

AST · строки 406–419

```
410 Операция — """Delete a marked frame by index.

    Args:
        sequence: The LevelSequence to modify.
        index: Index of the marked frame to delete.
    """
416 Если not sequence
417   Выбрасывает исключение — raise ValueError("Sequence is None.")
418 Вызывает sequence.delete_marked_frame(index)
419 Возвращает True
```

<a id="sym-2109397"></a>

## delete_all_marked_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 423 · function

```
bool delete_all_marked_frames(sequence: unreal.LevelSequence)
```

AST · строки 423–432

```
424 Операция — """Delete all marked frames from the sequence.

    Args:
        sequence: The LevelSequence to modify.
    """
429 Если not sequence
430   Выбрасывает исключение — raise ValueError("Sequence is None.")
431 Вызывает sequence.delete_marked_frames()
432 Возвращает True
```

<a id="sym-2109398"></a>

## find_marked_frame_by_label

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 436 · function

```
int find_marked_frame_by_label( sequence: unreal.LevelSequence, label: str )
```

AST · строки 436–451

```
440 Операция — """Find a marked frame by label.

    Args:
        sequence: The LevelSequence to search.
        label: The label to find.

    Returns:
        Index of the marked frame, or -1 if not found.
    """
449 Если not sequence
450   Выбрасывает исключение — raise ValueError("Sequence is None.")
451 Возвращает sequence.find_marked_frame_by_label(label)
```

<a id="sym-2109399"></a>

## get_tick_resolution

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 457 · function

```
unreal.FrameRate get_tick_resolution(sequence: unreal.LevelSequence)
```

AST · строки 457–468

```
458 Операция — """Get the internal tick resolution of a sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        The tick FrameRate.
    """
466 Если not sequence
467   Выбрасывает исключение — raise ValueError("Sequence is None.")
468 Возвращает sequence.get_tick_resolution()
```

<a id="sym-2109400"></a>

## set_tick_resolution

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 472 · function

```
bool set_tick_resolution( sequence: unreal.LevelSequence, numerator: int, denominator: int = 1 )
```

AST · строки 472–488

```
477 Операция — """Set the internal tick resolution of a sequence.

    Args:
        sequence: The LevelSequence to modify.
        numerator: Numerator of the frame rate.
        denominator: Denominator of the frame rate.
    """
484 Если not sequence
485   Выбрасывает исключение — raise ValueError("Sequence is None.")
486 Записывает в rate значение unreal.FrameRate(numerator=numerator, denominator=denominator)
487 Вызывает sequence.set_tick_resolution(rate)
488 Возвращает True
```

<a id="sym-2109401"></a>

## get_evaluation_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 492 · function

```
str get_evaluation_type(sequence: unreal.LevelSequence)
```

AST · строки 492–503

```
493 Операция — """Get the evaluation type of a sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        String representation of the evaluation type.
    """
501 Если not sequence
502   Выбрасывает исключение — raise ValueError("Sequence is None.")
503 Возвращает str(sequence.get_evaluation_type())
```

<a id="sym-2109402"></a>

## set_evaluation_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 507 · function

```
bool set_evaluation_type( sequence: unreal.LevelSequence, eval_type: str )
```

AST · строки 507–523

```
511 Операция — """Set the evaluation type of a sequence.

    Args:
        sequence: The LevelSequence to modify.
        eval_type: Evaluation type string (e.g. 'WITH_SUB_FRAMES', 'FRAME_LOCKED').
    """
517 Если not sequence
518   Выбрасывает исключение — raise ValueError("Sequence is None.")
519 Записывает в et значение unreal.MovieSceneEvaluationType.cast( {'WITH_SUB_FRAMES': 0, 'FRAME_LOCKED': 1}.get(eval_type.upper(), 0) )
522 Вызывает sequence.set_evaluation_type(et)
523 Возвращает True
```

<a id="sym-2109403"></a>

## get_clock_source

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 527 · function

```
str get_clock_source(sequence: unreal.LevelSequence)
```

AST · строки 527–538

```
528 Операция — """Get the clock source for the sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        String representation of the clock source.
    """
536 Если not sequence
537   Выбрасывает исключение — raise ValueError("Sequence is None.")
538 Возвращает str(sequence.get_clock_source())
```

<a id="sym-2109404"></a>

## set_clock_source

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 542 · function

```
bool set_clock_source( sequence: unreal.LevelSequence, clock_source: str )
```

AST · строки 542–560

```
546 Операция — """Set the clock source for the sequence.

    Args:
        sequence: The LevelSequence to modify.
        clock_source: Clock source string (e.g. 'TICK', 'PLATFORM', 'AUDIO', 'TIMECODE', 'CUSTOM').
    """
552 Если not sequence
553   Выбрасывает исключение — raise ValueError("Sequence is None.")
554 Записывает в cs_map значение { 'TICK': 0, 'PLATFORM': 1, 'AUDIO': 2, 'TIMECODE': 3, 'CUSTOM': 4, }
558 Записывает в cs значение unreal.UpdateClockSource.cast(cs_map.get(clock_source.upper(), 0))
559 Вызывает sequence.set_clock_source(cs)
560 Возвращает True
```

<a id="sym-2109405"></a>

## is_playback_range_locked

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 564 · function

```
bool is_playback_range_locked(sequence: unreal.LevelSequence)
```

AST · строки 564–575

```
565 Операция — """Check if the playback range is locked.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        True if the playback range is locked.
    """
573 Если not sequence
574   Выбрасывает исключение — raise ValueError("Sequence is None.")
575 Возвращает sequence.is_playback_range_locked()
```

<a id="sym-2109406"></a>

## set_playback_range_locked

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 579 · function

```
bool set_playback_range_locked( sequence: unreal.LevelSequence, locked: bool )
```

AST · строки 579–592

```
583 Операция — """Lock or unlock the playback range.

    Args:
        sequence: The LevelSequence to modify.
        locked: True to lock, False to unlock.
    """
589 Если not sequence
590   Выбрасывает исключение — raise ValueError("Sequence is None.")
591 Вызывает sequence.set_playback_range_locked(locked)
592 Возвращает True
```

<a id="sym-2109407"></a>

## add_actors

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 598 · function

```
list[unreal.SequencerBindingProxy] add_actors(actors: list[unreal.Actor])
```

AST · строки 598–610

```
599 Операция — """Add actors from the level to the currently open sequence.

    Args:
        actors: List of Actors to bind into the sequence.

    Returns:
        List of SequencerBindingProxy objects for the new bindings.
    """
607 Если not actors
608   Выбрасывает исключение — raise ValueError("Actor list is empty.")
609 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
610 Возвращает list(subsystem.add_actors(actors))
```

<a id="sym-2109408"></a>

## add_spawnable_from_instance

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 614 · function

```
unreal.SequencerBindingProxy add_spawnable_from_instance( sequence: unreal.LevelSequence, obj: unreal.Object )
```

AST · строки 614–631

```
618 Операция — """Create a spawnable binding from an existing object instance.

    Args:
        sequence: The LevelSequence to add the spawnable to.
        obj: The object to create a spawnable from.

    Returns:
        The SequencerBindingProxy for the new spawnable.
    """
627 Если not sequence
628   Выбрасывает исключение — raise ValueError("Sequence is None.")
629 Если not obj
630   Выбрасывает исключение — raise ValueError("Object is None.")
631 Возвращает sequence.add_spawnable_from_instance(obj)
```

<a id="sym-2109409"></a>

## add_spawnable_from_class

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 635 · function

```
unreal.SequencerBindingProxy add_spawnable_from_class( sequence: unreal.LevelSequence, actor_class_path: str )
```

AST · строки 635–657

```
639 Операция — """Create a spawnable binding from an actor class.

    Args:
        sequence: The LevelSequence to add the spawnable to.
        actor_class_path: Full class path, e.g. '/Script/Engine.CameraActor'
            or '/Script/CinematicCamera.CineCameraActor'.

    Returns:
        The SequencerBindingProxy for the new spawnable.
    """
649 Если not sequence
650   Выбрасывает исключение — raise ValueError("Sequence is None.")
651 Если not actor_class_path
652   Выбрасывает исключение — raise ValueError("Actor class path is empty.")
653 Записывает в actor_class значение unreal.load_object(None, actor_class_path)
654 Если not actor_class
655   Выбрасывает исключение — raise ValueError(f"Could not load class '{actor_class_path}'.")
656 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
657 Возвращает subsystem.add_spawnable_from_class(sequence, actor_class)
```

<a id="sym-2109410"></a>

## create_camera

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 661 · function

```
unreal.SequencerBindingProxy create_camera(spawnable: bool = True)
```

AST · строки 661–673

```
662 Операция — """Create a new cine camera actor in the sequence.

    Args:
        spawnable: If True, creates as a spawnable. If False, creates
            as a possessable placed in the level.

    Returns:
        The SequencerBindingProxy for the new camera.
    """
671 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
672 Записывает в binding, camera_actor значение subsystem.create_camera(spawnable)
673 Возвращает binding
```

<a id="sym-2109411"></a>

## get_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 677 · function

```
list[unreal.SequencerBindingProxy] get_bindings( sequence: unreal.LevelSequence )
```

AST · строки 677–690

```
680 Операция — """Get all bindings in the sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        List of SequencerBindingProxy objects.
    """
688 Если not sequence
689   Выбрасывает исключение — raise ValueError("Sequence is None.")
690 Возвращает list(sequence.get_bindings())
```

<a id="sym-2109412"></a>

## find_binding_by_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 694 · function

```
unreal.SequencerBindingProxy find_binding_by_name( sequence: unreal.LevelSequence, name: str )
```

AST · строки 694–711

```
698 Операция — """Find a binding by its display name.

    Args:
        sequence: The LevelSequence to search.
        name: The display name to match.

    Returns:
        The matching SequencerBindingProxy.
    """
707 Если not sequence
708   Выбрасывает исключение — raise ValueError("Sequence is None.")
709 Если not name
710   Выбрасывает исключение — raise ValueError("Name is empty.")
711 Возвращает sequence.find_binding_by_name(name)
```

<a id="sym-2109413"></a>

## get_binding_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 715 · function

```
str get_binding_name(binding: unreal.SequencerBindingProxy)
```

AST · строки 715–724

```
716 Операция — """Get the display name of a binding.

    Args:
        binding: The binding to query.

    Returns:
        The binding's display name.
    """
724 Возвращает str(binding.get_display_name())
```

<a id="sym-2109414"></a>

## set_binding_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 728 · function

```
bool set_binding_name(binding: unreal.SequencerBindingProxy, name: str)
```

AST · строки 728–738

```
729 Операция — """Set the display name of a binding.

    Args:
        binding: The binding to rename.
        name: The new display name.
    """
735 Если not name
736   Выбрасывает исключение — raise ValueError("Name is empty.")
737 Вызывает binding.set_display_name(name)
738 Возвращает True
```

<a id="sym-2109415"></a>

## remove_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 742 · function

```
bool remove_binding(binding: unreal.SequencerBindingProxy)
```

AST · строки 742–749

```
743 Операция — """Remove a binding from the sequence.

    Args:
        binding: The binding to remove.
    """
748 Вызывает binding.remove()
749 Возвращает True
```

<a id="sym-2109416"></a>

## get_bound_objects

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 753 · function

```
list[unreal.Object] get_bound_objects( binding: unreal.SequencerBindingProxy )
```

AST · строки 753–769

```
756 Операция — """Get the objects currently resolved by a binding.

    Args:
        binding: The binding to resolve.

    Returns:
        List of resolved UObject instances.
    """
764 Записывает в binding_id значение unreal.MovieSceneObjectBindingID()
765 Вызывает binding_id.set_editor_property("Guid", binding.get_id())
766 Записывает в results значение unreal.LevelSequenceEditorBlueprintLibrary.get_bound_objects( binding_id )
769 Возвращает list(results)
```

<a id="sym-2109417"></a>

## add_track_to_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 775 · function

```
unreal.MovieSceneTrack add_track_to_binding( binding: unreal.SequencerBindingProxy, track_type: unreal.Class )
```

AST · строки 775–795

```
779 Операция — """Add a track of the given type to a binding.

    Args:
        binding: The binding to add the track to.
        track_type: The track class (e.g. unreal.MovieSceneSkeletalAnimationTrack).

    Returns:
        The newly created MovieSceneTrack.
    """
788 Если not track_type
789   Выбрасывает исключение — raise ValueError("Track type is None.")
790 Записывает в track значение binding.add_track(track_type)
791 Если not track
792   Выбрасывает исключение — raise ValueError( f"Failed to add track of type '{track_type}' to binding." )
795 Возвращает track
```

<a id="sym-2109418"></a>

## add_track_to_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 799 · function

```
unreal.MovieSceneTrack add_track_to_sequence( sequence: unreal.LevelSequence, track_type: unreal.Class )
```

AST · строки 799–821

```
803 Операция — """Add a sequence-level (master) track.

    Args:
        sequence: The LevelSequence to add the track to.
        track_type: The track class (e.g. unreal.MovieSceneCameraCutTrack).

    Returns:
        The newly created MovieSceneTrack.
    """
812 Если not sequence
813   Выбрасывает исключение — raise ValueError("Sequence is None.")
814 Если not track_type
815   Выбрасывает исключение — raise ValueError("Track type is None.")
816 Записывает в track значение sequence.add_track(track_type)
817 Если not track
818   Выбрасывает исключение — raise ValueError( f"Failed to add track of type '{track_type}' to sequence." )
821 Возвращает track
```

<a id="sym-2109419"></a>

## get_tracks_on_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 825 · function

```
list[unreal.MovieSceneTrack] get_tracks_on_binding( binding: unreal.SequencerBindingProxy )
```

AST · строки 825–836

```
828 Операция — """Get all tracks on a binding.

    Args:
        binding: The binding to query.

    Returns:
        List of MovieSceneTrack objects.
    """
836 Возвращает list(binding.get_tracks())
```

<a id="sym-2109420"></a>

## get_tracks_on_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 840 · function

```
list[unreal.MovieSceneTrack] get_tracks_on_sequence( sequence: unreal.LevelSequence )
```

AST · строки 840–853

```
843 Операция — """Get all sequence-level (master) tracks.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        List of MovieSceneTrack objects.
    """
851 Если not sequence
852   Выбрасывает исключение — raise ValueError("Sequence is None.")
853 Возвращает list(sequence.get_tracks())
```

<a id="sym-2109421"></a>

## find_tracks_by_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 857 · function

```
list[unreal.MovieSceneTrack] find_tracks_by_type( binding: unreal.SequencerBindingProxy, track_type: unreal.Class )
```

AST · строки 857–872

```
861 Операция — """Find all tracks of a specific type on a binding.

    Args:
        binding: The binding to search.
        track_type: The track class to filter by.

    Returns:
        List of matching MovieSceneTrack objects.
    """
870 Если not track_type
871   Выбрасывает исключение — raise ValueError("Track type is None.")
872 Возвращает list(binding.find_tracks_by_type(track_type))
```

<a id="sym-2109422"></a>

## remove_track

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 876 · function

```
bool remove_track( binding: unreal.SequencerBindingProxy, track: unreal.MovieSceneTrack )
```

AST · строки 876–889

```
880 Операция — """Remove a track from a binding.

    Args:
        binding: The binding that owns the track.
        track: The track to remove.
    """
886 Если not track
887   Выбрасывает исключение — raise ValueError("Track is None.")
888 Вызывает binding.remove_track(track)
889 Возвращает True
```

<a id="sym-2109423"></a>

## remove_track_from_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 893 · function

```
bool remove_track_from_sequence( sequence: unreal.LevelSequence, track: unreal.MovieSceneTrack )
```

AST · строки 893–910

```
897 Операция — """Remove a sequence-level (master) track.

    Args:
        sequence: The LevelSequence to modify.
        track: The track to remove.

    Returns:
        True if the track was removed.
    """
906 Если not sequence
907   Выбрасывает исключение — raise ValueError("Sequence is None.")
908 Если not track
909   Выбрасывает исключение — raise ValueError("Track is None.")
910 Возвращает sequence.remove_track(track)
```

<a id="sym-2109424"></a>

## get_track_display_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 914 · function

```
str get_track_display_name(track: unreal.MovieSceneTrack)
```

AST · строки 914–925

```
915 Операция — """Get the display name of a track.

    Args:
        track: The track to query.

    Returns:
        The track's display name.
    """
923 Если not track
924   Выбрасывает исключение — raise ValueError("Track is None.")
925 Возвращает str(track.get_display_name())
```

<a id="sym-2109425"></a>

## set_track_display_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 929 · function

```
bool set_track_display_name(track: unreal.MovieSceneTrack, name: str)
```

AST · строки 929–941

```
930 Операция — """Set the display name of a track.

    Args:
        track: The track to rename.
        name: The new display name.
    """
936 Если not track
937   Выбрасывает исключение — raise ValueError("Track is None.")
938 Если not name
939   Выбрасывает исключение — raise ValueError("Name is empty.")
940 Вызывает track.set_display_name(name)
941 Возвращает True
```

<a id="sym-2109426"></a>

## add_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 947 · function

```
unreal.MovieSceneSection add_section(track: unreal.MovieSceneTrack)
```

AST · строки 947–961

```
948 Операция — """Add a new section to a track.

    Args:
        track: The track to add a section to.

    Returns:
        The newly created MovieSceneSection.
    """
956 Если not track
957   Выбрасывает исключение — raise ValueError("Track is None.")
958 Записывает в section значение track.add_section()
959 Если not section
960   Выбрасывает исключение — raise ValueError("Failed to add section to track.")
961 Возвращает section
```

<a id="sym-2109427"></a>

## get_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 965 · function

```
list[unreal.MovieSceneSection] get_sections(track: unreal.MovieSceneTrack)
```

AST · строки 965–976

```
966 Операция — """Get all sections on a track.

    Args:
        track: The track to query.

    Returns:
        List of MovieSceneSection objects.
    """
974 Если not track
975   Выбрасывает исключение — raise ValueError("Track is None.")
976 Возвращает list(track.get_sections())
```

<a id="sym-2109428"></a>

## remove_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 980 · function

```
bool remove_section( track: unreal.MovieSceneTrack, section: unreal.MovieSceneSection )
```

AST · строки 980–995

```
984 Операция — """Remove a section from a track.

    Args:
        track: The track that owns the section.
        section: The section to remove.
    """
990 Если not track
991   Выбрасывает исключение — raise ValueError("Track is None.")
992 Если not section
993   Выбрасывает исключение — raise ValueError("Section is None.")
994 Вызывает track.remove_section(section)
995 Возвращает True
```

<a id="sym-2109429"></a>

## set_section_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 999 · function

```
bool set_section_range( section: unreal.MovieSceneSection, start_frame: int, end_frame: int )
```

AST · строки 999–1019

```
1004 Операция — """Set the frame range of a section.

    Args:
        section: The section to modify.
        start_frame: The start frame.
        end_frame: The end frame.
    """
1011 Если not section
1012   Выбрасывает исключение — raise ValueError("Section is None.")
1013 Если start_frame >= end_frame
1014   Выбрасывает исключение — raise ValueError( f"Start frame ({start_frame}) must be less than end frame " f"({end_frame})." )
1018 Вызывает section.set_range(start_frame, end_frame)
1019 Возвращает True
```

<a id="sym-2109430"></a>

## get_section_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1023 · function

```
str get_section_range(section: unreal.MovieSceneSection)
```

AST · строки 1023–1037

```
1024 Операция — """Get the frame range of a section.

    Args:
        section: The section to query.

    Returns:
        JSON string with 'start' and 'end' integer frame numbers.
    """
1033 Если not section
1034   Выбрасывает исключение — raise ValueError("Section is None.")
1035 Записывает в start значение section.get_start_frame()
1036 Записывает в end значение section.get_end_frame()
1037 Возвращает json.dumps({"start": start, "end": end})
```

<a id="sym-2109431"></a>

## has_section_start_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1041 · function

```
bool has_section_start_frame(section: unreal.MovieSceneSection)
```

AST · строки 1041–1052

```
1042 Операция — """Check if a section has a bounded start frame (vs infinite).

    Args:
        section: The section to query.

    Returns:
        True if the start frame is bounded.
    """
1050 Если not section
1051   Выбрасывает исключение — raise ValueError("Section is None.")
1052 Возвращает section.has_start_frame()
```

<a id="sym-2109432"></a>

## has_section_end_frame

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1056 · function

```
bool has_section_end_frame(section: unreal.MovieSceneSection)
```

AST · строки 1056–1067

```
1057 Операция — """Check if a section has a bounded end frame (vs infinite).

    Args:
        section: The section to query.

    Returns:
        True if the end frame is bounded.
    """
1065 Если not section
1066   Выбрасывает исключение — raise ValueError("Section is None.")
1067 Возвращает section.has_end_frame()
```

<a id="sym-2109433"></a>

## set_section_start_bounded

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1071 · function

```
bool set_section_start_bounded( section: unreal.MovieSceneSection, bounded: bool )
```

AST · строки 1071–1084

```
1075 Операция — """Set whether the section start frame is bounded or infinite.

    Args:
        section: The section to modify.
        bounded: True for bounded, False for infinite.
    """
1081 Если not section
1082   Выбрасывает исключение — raise ValueError("Section is None.")
1083 Вызывает section.set_start_frame_bounded(bounded)
1084 Возвращает True
```

<a id="sym-2109434"></a>

## set_section_end_bounded

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1088 · function

```
bool set_section_end_bounded( section: unreal.MovieSceneSection, bounded: bool )
```

AST · строки 1088–1101

```
1092 Операция — """Set whether the section end frame is bounded or infinite.

    Args:
        section: The section to modify.
        bounded: True for bounded, False for infinite.
    """
1098 Если not section
1099   Выбрасывает исключение — raise ValueError("Section is None.")
1100 Вызывает section.set_end_frame_bounded(bounded)
1101 Возвращает True
```

<a id="sym-2109435"></a>

## set_camera_cut_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1105 · function

```
bool set_camera_cut_binding( section: unreal.MovieSceneCameraCutSection, camera_binding_id: str )
```

AST · строки 1105–1120

```
1109 Операция — """Set which camera a camera cut section uses.

    Args:
        section: The camera cut section.
        camera_binding_id: The binding ID of the camera (from get_bindings).
    """
1115 Если not section
1116   Выбрасывает исключение — raise ValueError("Section is None.")
1117 Записывает в binding_id значение unreal.MovieSceneObjectBindingID()
1118 Вызывает binding_id.set_editor_property("Guid", unreal.Guid(camera_binding_id))
1119 Вызывает section.set_camera_binding_id(binding_id)
1120 Возвращает True
```

<a id="sym-2109436"></a>

## set_section_ease_in

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1124 · function

```
bool set_section_ease_in(section: unreal.MovieSceneSection, duration: int)
```

AST · строки 1124–1138

```
1125 Операция — """Set the ease-in duration of a section in frames.

    Enables manual ease override if not already active.

    Args:
        section: The section to modify.
        duration: The ease-in duration in frames.
    """
1133 Если not section
1134   Выбрасывает исключение — raise ValueError("Section is None.")
1135 Если duration < 0
1136   Выбрасывает исключение — raise ValueError(f"Ease-in duration must be non-negative, got {duration}.")
1137 Вызывает section.set_ease_in_duration(duration)
1138 Возвращает True
```

<a id="sym-2109437"></a>

## set_section_ease_out

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1142 · function

```
bool set_section_ease_out(section: unreal.MovieSceneSection, duration: int)
```

AST · строки 1142–1158

```
1143 Операция — """Set the ease-out duration of a section in frames.

    Enables manual ease override if not already active.

    Args:
        section: The section to modify.
        duration: The ease-out duration in frames.
    """
1151 Если not section
1152   Выбрасывает исключение — raise ValueError("Section is None.")
1153 Если duration < 0
1154   Выбрасывает исключение — raise ValueError( f"Ease-out duration must be non-negative, got {duration}." )
1157 Вызывает section.set_ease_out_duration(duration)
1158 Возвращает True
```

<a id="sym-2109438"></a>

## get_section_ease_in

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1162 · function

```
int get_section_ease_in(section: unreal.MovieSceneSection)
```

AST · строки 1162–1173

```
1163 Операция — """Get the effective ease-in duration of a section in frames.

    Args:
        section: The section to query.

    Returns:
        The ease-in duration in frames.
    """
1171 Если not section
1172   Выбрасывает исключение — raise ValueError("Section is None.")
1173 Возвращает section.get_ease_in_duration()
```

<a id="sym-2109439"></a>

## get_section_ease_out

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1177 · function

```
int get_section_ease_out(section: unreal.MovieSceneSection)
```

AST · строки 1177–1188

```
1178 Операция — """Get the effective ease-out duration of a section in frames.

    Args:
        section: The section to query.

    Returns:
        The ease-out duration in frames.
    """
1186 Если not section
1187   Выбрасывает исключение — raise ValueError("Section is None.")
1188 Возвращает section.get_ease_out_duration()
```

<a id="sym-2109440"></a>

## set_section_blend_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1192 · function

```
bool set_section_blend_type( section: unreal.MovieSceneSection, blend_type: str )
```

AST · строки 1192–1219

```
1196 Операция — """Set the blend type of a section.

    Valid values: 'Absolute', 'Additive', 'Relative', 'Override'.

    Args:
        section: The section to modify.
        blend_type: The blend type name string.
    """
1204 Если not section
1205   Выбрасывает исключение — raise ValueError("Section is None.")
1206 Записывает в type_map значение { "absolute": unreal.MovieSceneBlendType.ABSOLUTE, "additive": unreal.MovieSceneBlendType.ADDITIVE, "relative": unreal.MovieSceneBlendType.RELATIVE, "override": unreal.MovieSceneBlendType.OVERRIDE, }
1212 Записывает в key значение blend_type.lower()
1213 Если key not in type_map
1214   Выбрасывает исключение — raise ValueError( f"Unknown blend type '{blend_type}'. " f"Valid values: {list(type_map.keys())}" )
1218 Вызывает section.set_blend_type(type_map[key])
1219 Возвращает True
```

<a id="sym-2109441"></a>

## get_section_blend_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1223 · function

```
str get_section_blend_type( section: unreal.MovieSceneSection )
```

AST · строки 1223–1237

```
1226 Операция — """Get the blend type of a section.

    Args:
        section: The section to query.

    Returns:
        The blend type name string (e.g. 'Absolute', 'Additive').
    """
1234 Если not section
1235   Выбрасывает исключение — raise ValueError("Section is None.")
1236 Записывает в opt значение section.get_blend_type()
1237 Возвращает str(opt.blend_type) if opt.is_valid else "None"
```

<a id="sym-2109442"></a>

## set_section_completion_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1241 · function

```
bool set_section_completion_mode( section: unreal.MovieSceneSection, completion_mode: str )
```

AST · строки 1241–1267

```
1245 Операция — """Set the completion mode of a section.

    Valid values: 'KeepState', 'RestoreState', 'ProjectDefault'.

    Args:
        section: The section to modify.
        completion_mode: The completion mode name string.
    """
1253 Если not section
1254   Выбрасывает исключение — raise ValueError("Section is None.")
1255 Записывает в mode_map значение { "keepstate": unreal.MovieSceneCompletionMode.KEEP_STATE, "restorestate": unreal.MovieSceneCompletionMode.RESTORE_STATE, "projectdefault": unreal.MovieSceneCompletionMode.PROJECT_DEFAULT, }
1260 Записывает в key значение completion_mode.lower().replace("_", "")
1261 Если key not in mode_map
1262   Выбрасывает исключение — raise ValueError( f"Unknown completion mode '{completion_mode}'. " f"Valid values: KeepState, RestoreState, ProjectDefault" )
1266 Вызывает section.set_completion_mode(mode_map[key])
1267 Возвращает True
```

<a id="sym-2109443"></a>

## get_section_completion_mode

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1271 · function

```
str get_section_completion_mode( section: unreal.MovieSceneSection )
```

AST · строки 1271–1284

```
1274 Операция — """Get the completion mode of a section.

    Args:
        section: The section to query.

    Returns:
        The completion mode name string.
    """
1282 Если not section
1283   Выбрасывает исключение — raise ValueError("Section is None.")
1284 Возвращает str(section.get_completion_mode())
```

<a id="sym-2109444"></a>

## get_section_properties

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1288 · function

```
str get_section_properties(section: unreal.MovieSceneSection)
```

AST · строки 1288–1311

```
1289 Операция — """Get all common properties of a section in a single call.

    Useful for testing and verification. Returns range, easing, blend
    type, and completion mode.

    Args:
        section: The section to query.

    Returns:
        JSON string with keys: 'start', 'end', 'ease_in', 'ease_out',
        'blend_type', 'completion_mode'.
    """
1302 Если not section
1303   Выбрасывает исключение — raise ValueError("Section is None.")
1304 Возвращает json.dumps({ "start": section.get_start_frame(), "end": section.get_end_frame(), "ease_in": section.get_ease_in_duration(), "ease_out": section.get_ease_out_duration(), "blend_type": str(section.get_blend_type().blend_type) if section.get_blend_type().is_valid else "None", "completion_mode": str(section.get_completion_mode()), })
```

<a id="sym-2109445"></a>

## get_selected_tracks

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1317 · function

```
list[unreal.MovieSceneTrack] get_selected_tracks()
```

AST · строки 1317–1325

```
1318 Операция — """Get the currently selected tracks in the Sequencer editor.

    Returns:
        List of selected MovieSceneTrack objects.
    """
1323 Возвращает list( unreal.LevelSequenceEditorBlueprintLibrary.get_selected_tracks() )
```

<a id="sym-2109446"></a>

## get_selected_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1329 · function

```
list[unreal.MovieSceneSection] get_selected_sections()
```

AST · строки 1329–1337

```
1330 Операция — """Get the currently selected sections in the Sequencer editor.

    Returns:
        List of selected MovieSceneSection objects.
    """
1335 Возвращает list( unreal.LevelSequenceEditorBlueprintLibrary.get_selected_sections() )
```

<a id="sym-2109447"></a>

## get_selected_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1341 · function

```
list[unreal.SequencerBindingProxy] get_selected_bindings()
```

AST · строки 1341–1349

```
1342 Операция — """Get the currently selected bindings in the Sequencer editor.

    Returns:
        List of selected SequencerBindingProxy objects.
    """
1347 Возвращает list( unreal.LevelSequenceEditorBlueprintLibrary.get_selected_bindings() )
```

<a id="sym-2109448"></a>

## get_selected_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1353 · function

```
list[unreal.MovieSceneFolder] get_selected_folders()
```

AST · строки 1353–1361

```
1354 Операция — """Get the currently selected folders in the Sequencer editor.

    Returns:
        List of selected MovieSceneFolder objects.
    """
1359 Возвращает list( unreal.LevelSequenceEditorBlueprintLibrary.get_selected_folders() )
```

<a id="sym-2109449"></a>

## select_tracks

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1365 · function

```
bool select_tracks(tracks: list[unreal.MovieSceneTrack])
```

AST · строки 1365–1372

```
1366 Операция — """Set the track selection in the Sequencer editor.

    Args:
        tracks: The tracks to select.
    """
1371 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.select_tracks(tracks)
1372 Возвращает True
```

<a id="sym-2109450"></a>

## select_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1376 · function

```
bool select_sections(sections: list[unreal.MovieSceneSection])
```

AST · строки 1376–1383

```
1377 Операция — """Set the section selection in the Sequencer editor.

    Args:
        sections: The sections to select.
    """
1382 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.select_sections(sections)
1383 Возвращает True
```

<a id="sym-2109451"></a>

## select_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1387 · function

```
bool select_bindings(bindings: list[unreal.SequencerBindingProxy])
```

AST · строки 1387–1394

```
1388 Операция — """Set the binding selection in the Sequencer editor.

    Args:
        bindings: The bindings to select.
    """
1393 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.select_bindings(bindings)
1394 Возвращает True
```

<a id="sym-2109452"></a>

## empty_selection

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1398 · function

```
bool empty_selection()
```

AST · строки 1398–1401

```
1399 Операция — """Clear all selection in the Sequencer editor."""
1400 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.empty_selection()
1401 Возвращает True
```

<a id="sym-2109453"></a>

## force_evaluate

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1405 · function

```
bool force_evaluate()
```

AST · строки 1405–1408

```
1406 Операция — """Force the Sequencer to evaluate and update the viewport."""
1407 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.force_update()
1408 Возвращает True
```

<a id="sym-2109454"></a>

## set_camera_lock

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1412 · function

```
bool set_camera_lock(lock: bool)
```

AST · строки 1412–1421

```
1413 Операция — """Lock or unlock the camera cut to the viewport.

    Args:
        lock: True to lock the camera to the viewport, False to unlock.
    """
1418 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_lock_camera_cut_to_viewport( lock )
1421 Возвращает True
```

<a id="sym-2109455"></a>

## select_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1425 · function

```
bool select_folders(folders: list[unreal.MovieSceneFolder])
```

AST · строки 1425–1432

```
1426 Операция — """Set the folder selection in the Sequencer editor.

    Args:
        folders: The folders to select.
    """
1431 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.select_folders(folders)
1432 Возвращает True
```

<a id="sym-2109456"></a>

## is_camera_cut_locked

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1436 · function

```
bool is_camera_cut_locked()
```

AST · строки 1436–1442

```
1437 Операция — """Check if the camera cut is locked to the viewport.

    Returns:
        True if the camera is locked to the viewport.
    """
1442 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.is_camera_cut_locked_to_viewport()
```

<a id="sym-2109457"></a>

## play_to

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1446 · function

```
bool play_to(frame: int)
```

AST · строки 1446–1457

```
1447 Операция — """Play from the current position to a specific frame, then stop.

    Args:
        frame: The target frame number in display rate.
    """
1452 Записывает в params значение unreal.MovieSceneSequencePlaybackParams()
1453 Записывает в params.frame значение unreal.FrameTime( frame_number=unreal.FrameNumber(value=frame) )
1456 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.play_to(params)
1457 Возвращает True
```

<a id="sym-2109458"></a>

## get_selection_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1461 · function

```
str get_selection_range()
```

AST · строки 1461–1470

```
1462 Операция — """Get the selection range (green bar) start and end frames.

    Returns:
        JSON string with 'start' and 'end' frame numbers.
    """
1468 Записывает в start значение unreal.LevelSequenceEditorBlueprintLibrary.get_selection_range_start()
1469 Записывает в end значение unreal.LevelSequenceEditorBlueprintLibrary.get_selection_range_end()
1470 Возвращает json.dumps({"start": start, "end": end})
```

<a id="sym-2109459"></a>

## set_selection_range

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1474 · function

```
bool set_selection_range(start_frame: int, end_frame: int)
```

AST · строки 1474–1487

```
1475 Операция — """Set the selection range (green bar) start and end frames.

    Args:
        start_frame: The start frame number.
        end_frame: The end frame number.
    """
1481 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_selection_range_start( start_frame )
1484 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_selection_range_end( end_frame )
1487 Возвращает True
```

<a id="sym-2109460"></a>

## add_actors_by_name

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1491 · function

```
list[unreal.SequencerBindingProxy] add_actors_by_name(actor_names: list[str])
```

AST · строки 1491–1517

```
1492 Операция — """Add actors to the sequence by their names in the level.

    Finds actors by label in the current level and adds them to the
    currently open sequence as possessable bindings.

    Args:
        actor_names: List of actor label strings to find and add.

    Returns:
        List of SequencerBindingProxy for the added actors.
    """
1503 Если not actor_names
1504   Выбрасывает исключение — raise ValueError("Actor names list is empty.")
1505 Записывает в all_actors значение unreal.EditorLevelLibrary.get_all_level_actors()
1506 Записывает в matched значение [ a for a in all_actors if a.get_actor_label() in actor_names ]
1510 Если not matched
1511   Выбрасывает исключение — raise ValueError( f"No actors found with names: {actor_names}" )
1514 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
1517 Возвращает list(subsystem.add_actors(matched))
```

<a id="sym-2109461"></a>

## add_root_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1523 · function

```
unreal.MovieSceneFolder add_root_folder( sequence: unreal.LevelSequence, name: str )
```

AST · строки 1523–1540

```
1527 Операция — """Create a new root-level folder in the sequence.

    Args:
        sequence: The LevelSequence to add the folder to.
        name: The folder name.

    Returns:
        The newly created MovieSceneFolder.
    """
1536 Если not sequence
1537   Выбрасывает исключение — raise ValueError("Sequence is None.")
1538 Если not name
1539   Выбрасывает исключение — raise ValueError("Folder name is empty.")
1540 Возвращает sequence.add_root_folder_to_sequence(name)
```

<a id="sym-2109462"></a>

## get_root_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1544 · function

```
list[unreal.MovieSceneFolder] get_root_folders( sequence: unreal.LevelSequence )
```

AST · строки 1544–1557

```
1547 Операция — """Get all root-level folders in the sequence.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        List of root MovieSceneFolder objects.
    """
1555 Если not sequence
1556   Выбрасывает исключение — raise ValueError("Sequence is None.")
1557 Возвращает list(sequence.get_root_folders_in_sequence())
```

<a id="sym-2109463"></a>

## remove_root_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1561 · function

```
bool remove_root_folder( sequence: unreal.LevelSequence, folder: unreal.MovieSceneFolder )
```

AST · строки 1561–1576

```
1565 Операция — """Remove a root-level folder from the sequence.

    Args:
        sequence: The LevelSequence to modify.
        folder: The folder to remove.
    """
1571 Если not sequence
1572   Выбрасывает исключение — raise ValueError("Sequence is None.")
1573 Если not folder
1574   Выбрасывает исключение — raise ValueError("Folder is None.")
1575 Вызывает sequence.remove_root_folder_from_sequence(folder)
1576 Возвращает True
```

<a id="sym-2109464"></a>

## add_track_to_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1580 · function

```
bool add_track_to_folder( folder: unreal.MovieSceneFolder, track: unreal.MovieSceneTrack )
```

AST · строки 1580–1595

```
1584 Операция — """Add a track into a folder for organization.

    Args:
        folder: The folder to add the track to.
        track: The track to organize.
    """
1590 Если not folder
1591   Выбрасывает исключение — raise ValueError("Folder is None.")
1592 Если not track
1593   Выбрасывает исключение — raise ValueError("Track is None.")
1594 Вызывает folder.add_child_track(track)
1595 Возвращает True
```

<a id="sym-2109465"></a>

## add_binding_to_folder

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1599 · function

```
bool add_binding_to_folder( folder: unreal.MovieSceneFolder, binding: unreal.SequencerBindingProxy )
```

AST · строки 1599–1612

```
1603 Операция — """Add a binding into a folder for organization.

    Args:
        folder: The folder to add the binding to.
        binding: The binding to organize.
    """
1609 Если not folder
1610   Выбрасывает исключение — raise ValueError("Folder is None.")
1611 Вызывает folder.add_child_object_binding(binding)
1612 Возвращает True
```

<a id="sym-2109466"></a>

## get_folder_contents

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1616 · function

```
str get_folder_contents(folder: unreal.MovieSceneFolder)
```

AST · строки 1616–1636

```
1617 Операция — """Get the tracks and bindings inside a folder.

    Args:
        folder: The folder to inspect.

    Returns:
        JSON string with 'track_count' and 'binding_count', plus
        'track_names' and 'binding_names' lists.
    """
1627 Если not folder
1628   Выбрасывает исключение — raise ValueError("Folder is None.")
1629 Записывает в tracks значение list(folder.get_child_tracks())
1630 Записывает в bindings значение list(folder.get_child_object_bindings())
1631 Возвращает json.dumps({ "track_count": len(tracks), "binding_count": len(bindings), "track_names": [str(t.get_display_name()) for t in tracks], "binding_names": [str(b.get_display_name()) for b in bindings], })
```

<a id="sym-2109467"></a>

## focus_sub_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1642 · function

```
bool focus_sub_sequence(sub_section: unreal.MovieSceneSubSection)
```

AST · строки 1642–1654

```
1643 Операция — """Navigate into a sub-sequence via its sub-section.

    Use get_sections() on a sub-track to find the sub-section, then pass
    it here to focus the sub-sequence it references.

    Args:
        sub_section: The sub-section referencing the sub-sequence to focus.
    """
1651 Если not sub_section
1652   Выбрасывает исключение — raise ValueError("Sub-section is None.")
1653 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_level_sequence(sub_section)
1654 Возвращает True
```

<a id="sym-2109468"></a>

## focus_parent_sequence

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1658 · function

```
bool focus_parent_sequence()
```

AST · строки 1658–1661

```
1659 Операция — """Navigate up one level in the sub-sequence hierarchy."""
1660 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_parent_sequence()
1661 Возвращает True
```

<a id="sym-2109469"></a>

## get_sub_sequence_hierarchy

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1665 · function

```
list[unreal.MovieSceneSubSection] get_sub_sequence_hierarchy()
```

AST · строки 1665–1676

```
1666 Операция — """Get the current sub-sequence hierarchy path.

    Returns a list of sub-sections from the root down to the currently
    focused sub-sequence.

    Returns:
        List of sub-section objects in the hierarchy path.
    """
1674 Возвращает list( unreal.LevelSequenceEditorBlueprintLibrary.get_sub_sequence_hierarchy() )
```

<a id="sym-2109470"></a>

## get_sequence_lock_state

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1680 · function

```
bool get_sequence_lock_state()
```

AST · строки 1680–1686

```
1681 Операция — """Check whether the current level sequence is locked.

    Returns:
        True if the sequence is locked, False otherwise.
    """
1686 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.is_level_sequence_locked()
```

<a id="sym-2109471"></a>

## add_event_trigger_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1692 · function

```
unreal.MovieSceneEventTriggerSection add_event_trigger_section( track: unreal.MovieSceneEventTrack )
```

AST · строки 1692–1705

```
1695 Операция — """Add an event trigger section to an event track.

    Args:
        track: The event track.

    Returns:
        The new trigger section.
    """
1703 Если not track
1704   Выбрасывает исключение — raise ValueError("Track is None.")
1705 Возвращает track.add_event_trigger_section()
```

<a id="sym-2109472"></a>

## add_event_repeater_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1709 · function

```
unreal.MovieSceneEventRepeaterSection add_event_repeater_section( track: unreal.MovieSceneEventTrack )
```

AST · строки 1709–1722

```
1712 Операция — """Add an event repeater section to an event track.

    Args:
        track: The event track.

    Returns:
        The new repeater section.
    """
1720 Если not track
1721   Выбрасывает исключение — raise ValueError("Track is None.")
1722 Возвращает track.add_event_repeater_section()
```

<a id="sym-2109473"></a>

## add_actors_to_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1728 · function

```
bool add_actors_to_binding( actors: list[unreal.Actor], binding: unreal.SequencerBindingProxy, )
```

AST · строки 1728–1740

```
1732 Операция — """Add actors to an existing binding.

    Args:
        actors: List of Actor objects to add.
        binding: The binding to add actors to.
    """
1738 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1739 Вызывает subsystem.add_actors_to_binding(actors, binding)
1740 Возвращает True
```

<a id="sym-2109474"></a>

## replace_binding_with_actors

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1744 · function

```
bool replace_binding_with_actors( actors: list[unreal.Actor], binding: unreal.SequencerBindingProxy, )
```

AST · строки 1744–1756

```
1748 Операция — """Replace all bound actors on a binding with new ones.

    Args:
        actors: List of Actor objects to bind.
        binding: The binding to replace actors on.
    """
1754 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1755 Вызывает subsystem.replace_binding_with_actors(actors, binding)
1756 Возвращает True
```

<a id="sym-2109475"></a>

## remove_actors_from_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1760 · function

```
bool remove_actors_from_binding( actors: list[unreal.Actor], binding: unreal.SequencerBindingProxy, )
```

AST · строки 1760–1772

```
1764 Операция — """Remove specific actors from a binding.

    Args:
        actors: List of Actor objects to remove.
        binding: The binding to remove actors from.
    """
1770 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1771 Вызывает subsystem.remove_actors_from_binding(actors, binding)
1772 Возвращает True
```

<a id="sym-2109476"></a>

## remove_all_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1776 · function

```
bool remove_all_bindings(binding: unreal.SequencerBindingProxy)
```

AST · строки 1776–1784

```
1777 Операция — """Remove all bound actors from a binding.

    Args:
        binding: The binding to clear.
    """
1782 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1783 Вызывает subsystem.remove_all_bindings(binding)
1784 Возвращает True
```

<a id="sym-2109477"></a>

## remove_invalid_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1788 · function

```
bool remove_invalid_bindings(binding: unreal.SequencerBindingProxy)
```

AST · строки 1788–1796

```
1789 Операция — """Remove missing or broken actor references from a binding.

    Args:
        binding: The binding to clean up.
    """
1794 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1795 Вызывает subsystem.remove_invalid_bindings(binding)
1796 Возвращает True
```

<a id="sym-2109478"></a>

## rebind_component

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1800 · function

```
bool rebind_component( component_bindings: list[unreal.SequencerBindingProxy], component_name: str, )
```

AST · строки 1800–1813

```
1804 Операция — """Rebind component bindings to a named component.

    Args:
        component_bindings: List of SequencerBindingProxy for the
            component bindings to rebind.
        component_name: Name of the target component.
    """
1811 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1812 Вызывает subsystem.rebind_component(component_bindings, component_name)
1813 Возвращает True
```

<a id="sym-2109479"></a>

## fix_actor_references

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1817 · function

```
bool fix_actor_references()
```

AST · строки 1817–1821

```
1818 Операция — """Attempt to auto-fix broken actor references in the current sequence."""
1819 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1820 Вызывает subsystem.fix_actor_references()
1821 Возвращает True
```

<a id="sym-2109480"></a>

## get_track_filter_names

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1827 · function

```
list[str] get_track_filter_names()
```

AST · строки 1827–1836

```
1828 Операция — """Get all available track filter names.

    Returns:
        List of track filter name strings.
    """
1833 Возвращает [ str(n) for n in unreal.LevelSequenceEditorBlueprintLibrary.get_track_filter_names() ]
```

<a id="sym-2109481"></a>

## is_track_filter_active

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1840 · function

```
bool is_track_filter_active(name: str)
```

AST · строки 1840–1849

```
1841 Операция — """Check whether a track filter is currently active.

    Args:
        name: The track filter name.

    Returns:
        True if the filter is active.
    """
1849 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.is_track_filter_enabled(unreal.Text(name))
```

<a id="sym-2109482"></a>

## set_track_filter_active

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1853 · function

```
bool set_track_filter_active(name: str, active: bool)
```

AST · строки 1853–1861

```
1854 Операция — """Enable or disable a track filter.

    Args:
        name: The track filter name.
        active: True to enable, False to disable.
    """
1860 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_track_filter_enabled(unreal.Text(name), active)
1861 Возвращает True
```

<a id="sym-2109483"></a>

## is_sequence_locked

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1867 · function

```
bool is_sequence_locked()
```

AST · строки 1867–1873

```
1868 Операция — """Check if the current sequence and its descendants are locked.

    Returns:
        True if the sequence is locked.
    """
1873 Возвращает unreal.LevelSequenceEditorBlueprintLibrary.is_level_sequence_locked()
```

<a id="sym-2109484"></a>

## set_sequence_locked

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1877 · function

```
bool set_sequence_locked(lock: bool)
```

AST · строки 1877–1884

```
1878 Операция — """Lock or unlock the current sequence and its descendants.

    Args:
        lock: True to lock, False to unlock.
    """
1883 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_lock_level_sequence(lock)
1884 Возвращает True
```

<a id="sym-2109485"></a>

## bake_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1888 · function

```
bool bake_transform(bindings: list[unreal.SequencerBindingProxy])
```

AST · строки 1888–1899

```
1889 Операция — """Bake transforms for the given bindings at every frame.

    Args:
        bindings: List of SequencerBindingProxy objects to bake.

    Returns:
        True if the bake succeeded.
    """
1897 Записывает в subsystem значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
1898 Записывает в settings значение unreal.BakingAnimationKeySettings()
1899 Возвращает subsystem.bake_transform_with_settings(bindings, settings)
```

<a id="sym-2109486"></a>

## get_child_possessables

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1905 · function

```
list[unreal.SequencerBindingProxy] get_child_possessables( binding: unreal.SequencerBindingProxy, )
```

AST · строки 1905–1921

```
1908 Операция — """Get component bindings under an actor binding.

    Actor bindings can own child possessable bindings for their
    components (e.g. SkeletalMeshComponent, CameraComponent).
    Use this to find the component binding when you need to add
    tracks to a specific component rather than the actor.

    Args:
        binding: The actor-level binding to query.

    Returns:
        List of child component SequencerBindingProxy objects.
    """
1921 Возвращает list(binding.get_child_possessables())
```

<a id="sym-2109487"></a>

## get_binding_id

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1925 · function

```
unreal.MovieSceneObjectBindingID get_binding_id( sequence: unreal.LevelSequence, binding: unreal.SequencerBindingProxy, )
```

AST · строки 1925–1941

```
1929 Операция — """Get the binding ID for a binding proxy.

    The binding ID can be used with get_bound_objects to resolve
    what actor or component the binding references at runtime.

    Args:
        sequence: The LevelSequence containing the binding.
        binding: The binding to get the ID for.

    Returns:
        The MovieSceneObjectBindingID.
    """
1941 Возвращает sequence.get_binding_id(binding)
```

<a id="sym-2109488"></a>

## get_section_to_key

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1945 · function

```
unreal.MovieSceneSection get_section_to_key( track: unreal.MovieSceneTrack, )
```

AST · строки 1945–1960

```
1948 Операция — """Get the active section that receives new keys on a track.

    When keying properties, Sequencer writes to a specific section.
    This returns that section, which is usually the first section
    or the one the user has designated.

    Args:
        track: The track to query.

    Returns:
        The section that receives new keyframes.
    """
1960 Возвращает track.get_section_to_key()
```

<a id="sym-2109489"></a>

## set_property_name_and_path

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1964 · function

```
bool set_property_name_and_path( track: unreal.MovieScenePropertyTrack, display_name: str, property_path: str, )
```

AST · строки 1964–1986

```
1969 Операция — """Configure a property track to animate a specific UProperty.

    This binds a generic property track (Float, Bool, Byte, etc.)
    to a specific property on the bound object. For nested properties
    use dot notation in the path.

    Examples:
        display_name="Intensity", property_path="Intensity"
        display_name="Focus Distance", property_path="FocusSettings.ManualFocusDistance"
        display_name="Animation Mode", property_path="AnimationMode"

    Args:
        track: The property track to configure.
        display_name: Human-readable name shown in Sequencer UI.
        property_path: The UProperty path on the bound object.
    """
1985 Вызывает track.set_property_name_and_path(display_name, property_path)
1986 Возвращает True
```

<a id="sym-2109490"></a>

## set_byte_track_enum

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 1990 · function

```
bool set_byte_track_enum( track: unreal.MovieSceneByteTrack, enum_class_path: str, )
```

AST · строки 1990–2010

```
1994 Операция — """Configure a byte track to use a specific enum type.

    Byte tracks can animate enum properties. Call this after
    adding the track and before setting property_name_and_path.

    Args:
        track: The byte track to configure.
        enum_class_path: Path to the enum (e.g. the result of
            unreal.AnimationMode.static_enum()).
    """
2004 Записывает в enum_obj значение unreal.load_object(name=enum_class_path)
2005 Если not enum_obj
2006   Выбрасывает исключение — raise ValueError( f"Could not load enum object '{enum_class_path}'." )
2009 Вызывает track.set_byte_track_enum(enum_obj)
2010 Возвращает True
```

<a id="sym-2109491"></a>

## set_section_animation

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2014 · function

```
bool set_section_animation( section: unreal.MovieSceneSkeletalAnimationSection, anim_sequence_path: str, )
```

AST · строки 2014–2031

```
2018 Операция — """Set the animation asset on a skeletal animation section.

    After adding a MovieSceneSkeletalAnimationTrack and section,
    call this to assign which AnimSequence plays in that section.

    Args:
        section: The skeletal animation section.
        anim_sequence_path: Content path to the AnimSequence asset.
    """
2027 Записывает в anim значение unreal.load_asset(anim_sequence_path)
2028 Если not anim
2029   Выбрасывает исключение — raise ValueError(f"Animation not found: {anim_sequence_path}")
2030 Записывает в section.params.animation значение anim
2031 Возвращает True
```

<a id="sym-2109492"></a>

## set_section_pre_roll_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2035 · function

```
bool set_section_pre_roll_frames( section: unreal.MovieSceneSection, frames: int, )
```

AST · строки 2035–2057

```
2039 Операция — """Set the number of frames to pre-roll this section before it starts.

    Pre-roll evaluates the section before its real start so physics,
    cloth, or simulation state can warm up. The pre-roll frames do not
    affect the rendered output of the section.

    Args:
        section: The section to configure.
        frames: Number of frames to pre-roll (must be >= 0).

    Returns:
        True when set successfully.
    """
2052 Если not section
2053   Выбрасывает исключение — raise ValueError("Section is None.")
2054 Если frames < 0
2055   Выбрасывает исключение — raise ValueError(f"Pre-roll frames must be >= 0, got {frames}.")
2056 Вызывает section.set_pre_roll_frames(int(frames))
2057 Возвращает True
```

<a id="sym-2109493"></a>

## get_section_pre_roll_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2061 · function

```
int get_section_pre_roll_frames( section: unreal.MovieSceneSection, )
```

AST · строки 2061–2074

```
2064 Операция — """Get the number of pre-roll frames configured on a section.

    Args:
        section: The section to query.

    Returns:
        The pre-roll frame count.
    """
2072 Если not section
2073   Выбрасывает исключение — raise ValueError("Section is None.")
2074 Возвращает section.get_pre_roll_frames()
```

<a id="sym-2109494"></a>

## set_section_post_roll_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2078 · function

```
bool set_section_post_roll_frames( section: unreal.MovieSceneSection, frames: int, )
```

AST · строки 2078–2099

```
2082 Операция — """Set the number of frames to post-roll this section after it ends.

    Post-roll continues evaluation after the section's real end, useful
    for simulations that need to settle.

    Args:
        section: The section to configure.
        frames: Number of frames to post-roll (must be >= 0).

    Returns:
        True when set successfully.
    """
2094 Если not section
2095   Выбрасывает исключение — raise ValueError("Section is None.")
2096 Если frames < 0
2097   Выбрасывает исключение — raise ValueError(f"Post-roll frames must be >= 0, got {frames}.")
2098 Вызывает section.set_post_roll_frames(int(frames))
2099 Возвращает True
```

<a id="sym-2109495"></a>

## get_section_post_roll_frames

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2103 · function

```
int get_section_post_roll_frames( section: unreal.MovieSceneSection, )
```

AST · строки 2103–2116

```
2106 Операция — """Get the number of post-roll frames configured on a section.

    Args:
        section: The section to query.

    Returns:
        The post-roll frame count.
    """
2114 Если not section
2115   Выбрасывает исключение — raise ValueError("Section is None.")
2116 Возвращает section.get_post_roll_frames()
```

<a id="sym-2109496"></a>

## find_binding_by_tag

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2120 · function

```
unreal.MovieSceneObjectBindingID find_binding_by_tag( sequence: unreal.LevelSequence, tag_name: str, )
```

AST · строки 2120–2143

```
2124 Операция — """Find the first binding with the given tag in the sequence.

    Tags are authored via tag_binding() in this toolset, or via
    RMB -> Expose on a binding in the Sequencer editor.

    Args:
        sequence: The LevelSequence to search.
        tag_name: The tag name to look up.

    Returns:
        The first matching FMovieSceneObjectBindingID. When no
        binding carries the tag, a default-constructed (invalid)
        ID is returned - check `.is_valid()` on the result, or call
        find_bindings_by_tag() and test the list length instead.
    """
2139 Если not sequence
2140   Выбрасывает исключение — raise ValueError("Sequence is None.")
2141 Если not tag_name
2142   Выбрасывает исключение — raise ValueError("Tag name is empty.")
2143 Возвращает sequence.find_binding_by_tag(tag_name)
```

<a id="sym-2109497"></a>

## find_bindings_by_tag

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2147 · function

```
list[unreal.MovieSceneObjectBindingID] find_bindings_by_tag( sequence: unreal.LevelSequence, tag_name: str, )
```

AST · строки 2147–2164

```
2151 Операция — """Find all bindings with the given tag in the sequence.

    Args:
        sequence: The LevelSequence to search.
        tag_name: The tag name to look up.

    Returns:
        List of matching FMovieSceneObjectBindingID objects.
    """
2160 Если not sequence
2161   Выбрасывает исключение — raise ValueError("Sequence is None.")
2162 Если not tag_name
2163   Выбрасывает исключение — raise ValueError("Tag name is empty.")
2164 Возвращает list(sequence.find_bindings_by_tag(tag_name))
```

<a id="sym-2109498"></a>

## get_all_binding_tags

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2168 · function

```
list[str] get_all_binding_tags( sequence: unreal.LevelSequence, )
```

AST · строки 2168–2183

```
2171 Операция — """Get every tag name registered in the sequence.

    Uses the MovieSceneBindingTagExtensions C++ library.

    Args:
        sequence: The LevelSequence to query.

    Returns:
        List of tag name strings.
    """
2181 Если not sequence
2182   Выбрасывает исключение — raise ValueError("Sequence is None.")
2183 Возвращает [str(n) for n in sequence.get_all_binding_tags()]
```

<a id="sym-2109499"></a>

## get_binding_tags

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2187 · function

```
list[str] get_binding_tags( binding: unreal.SequencerBindingProxy, )
```

AST · строки 2187–2200

```
2190 Операция — """Get the tags currently attached to a specific binding.

    Args:
        binding: The binding to query.

    Returns:
        List of tag name strings.
    """
2198 Если not binding
2199   Выбрасывает исключение — raise ValueError("Binding is None.")
2200 Возвращает [str(n) for n in binding.get_binding_tags()]
```

<a id="sym-2109500"></a>

## tag_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2204 · function

```
bool tag_binding( binding: unreal.SequencerBindingProxy, tag_name: str, )
```

AST · строки 2204–2223

```
2208 Операция — """Attach a tag to a binding.

    If the tag has not been seen in the sequence before, it is
    automatically registered.

    Args:
        binding: The binding to tag.
        tag_name: The tag name.

    Returns:
        True on success.
    """
2220 Если not tag_name
2221   Выбрасывает исключение — raise ValueError("Tag name is empty.")
2222 Вызывает binding.tag_binding(tag_name)
2223 Возвращает True
```

<a id="sym-2109501"></a>

## untag_binding

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2227 · function

```
bool untag_binding( binding: unreal.SequencerBindingProxy, tag_name: str, )
```

AST · строки 2227–2243

```
2231 Операция — """Remove a tag from a binding.

    Args:
        binding: The binding to untag.
        tag_name: The tag name to remove.

    Returns:
        True on success. No-op if the binding did not have the tag.
    """
2240 Если not tag_name
2241   Выбрасывает исключение — raise ValueError("Tag name is empty.")
2242 Вызывает binding.untag_binding(tag_name)
2243 Возвращает True
```

<a id="sym-2109502"></a>

## remove_binding_tag

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2247 · function

```
bool remove_binding_tag( sequence: unreal.LevelSequence, tag_name: str, )
```

AST · строки 2247–2268

```
2251 Операция — """Remove a tag from the sequence entirely.

    Clears the tag from every binding that had it and unregisters the
    tag name from the sequence.

    Args:
        sequence: The LevelSequence.
        tag_name: The tag name to remove.

    Returns:
        True on success.
    """
2263 Если not sequence
2264   Выбрасывает исключение — raise ValueError("Sequence is None.")
2265 Если not tag_name
2266   Выбрасывает исключение — raise ValueError("Tag name is empty.")
2267 Вызывает sequence.remove_binding_tag(tag_name)
2268 Возвращает True
```

<a id="sym-2109503"></a>

## copy_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2272 · function

```
str copy_bindings( bindings: list[unreal.SequencerBindingProxy], )
```

AST · строки 2272–2290

```
2275 Операция — """Copy one or more bindings to the Sequencer clipboard.

    Returns a paste token that can be passed to paste_bindings, or an
    empty string to consume from the clipboard. The token also lands
    in the editor clipboard for interactive use.

    Args:
        bindings: The bindings to copy.

    Returns:
        The paste token string.
    """
2287 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2290 Возвращает subsystem.copy_bindings(bindings)
```

<a id="sym-2109504"></a>

## paste_bindings

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2294 · function

```
list[unreal.SequencerBindingProxy] paste_bindings( paste_token: str, sequence: unreal.LevelSequence, parent_folder: unreal.MovieSceneFolder | None = None, )
```

AST · строки 2294–2318

```
2299 Операция — """Paste bindings from the clipboard (or a token returned by copy_bindings).

    Args:
        paste_token: Token from copy_bindings, or empty string to use the
            editor clipboard.
        sequence: Destination sequence (informational; the subsystem
            pastes into the active sequence).
        parent_folder: Optional folder to paste into.

    Returns:
        List of newly-created bindings.
    """
2311 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2314 Записывает в paste_params значение unreal.MovieScenePasteBindingsParams()
2315 Записывает в paste_params.bindings значение []
2316 Записывает в paste_params.folders значение []
2317 Записывает в paste_params.parent_folder значение parent_folder
2318 Возвращает list(subsystem.paste_bindings(paste_token, paste_params))
```

<a id="sym-2109505"></a>

## copy_tracks

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2322 · function

```
str copy_tracks( tracks: list[unreal.MovieSceneTrack], )
```

AST · строки 2322–2336

```
2325 Операция — """Copy one or more tracks to the Sequencer clipboard.

    Args:
        tracks: The tracks to copy.

    Returns:
        The paste token string.
    """
2333 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2336 Возвращает subsystem.copy_tracks(tracks)
```

<a id="sym-2109506"></a>

## paste_tracks

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2340 · function

```
list[unreal.MovieSceneTrack] paste_tracks( paste_token: str, sequence: unreal.LevelSequence, target_bindings: list[unreal.SequencerBindingProxy], parent_folder: unreal.MovieSceneFolder = None, )
```

AST · строки 2340–2366

```
2346 Операция — """Paste tracks from the clipboard onto the given bindings.

    Args:
        paste_token: Token from copy_tracks, or empty string.
        sequence: Destination sequence.
        target_bindings: Bindings to paste the tracks onto. Pass an empty
            list to paste as sequence-level tracks.
        parent_folder: Optional folder to place the pasted tracks under.

    Returns:
        List of newly-created tracks.
    """
2358 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2361 Записывает в paste_params значение unreal.MovieScenePasteTracksParams()
2362 Записывает в paste_params.sequence значение sequence
2363 Записывает в paste_params.bindings значение target_bindings or []
2364 Записывает в paste_params.folders значение []
2365 Записывает в paste_params.parent_folder значение parent_folder
2366 Возвращает list(subsystem.paste_tracks(paste_token, paste_params))
```

<a id="sym-2109507"></a>

## copy_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2370 · function

```
str copy_sections( sections: list[unreal.MovieSceneSection], )
```

AST · строки 2370–2384

```
2373 Операция — """Copy one or more sections to the Sequencer clipboard.

    Args:
        sections: The sections to copy.

    Returns:
        The paste token string.
    """
2381 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2384 Возвращает subsystem.copy_sections(sections)
```

<a id="sym-2109508"></a>

## paste_sections

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2388 · function

```
list[unreal.MovieSceneSection] paste_sections( paste_token: str, target_tracks: list[unreal.MovieSceneTrack], paste_frame: int = 0, )
```

AST · строки 2388–2412

```
2393 Операция — """Paste sections from the clipboard onto the given tracks.

    Args:
        paste_token: Token from copy_sections, or empty string.
        target_tracks: Tracks to paste the sections onto.
        paste_frame: Frame at which to start the pasted sections.

    Returns:
        List of newly-created sections.
    """
2403 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2406 Записывает в paste_params значение unreal.MovieScenePasteSectionsParams()
2407 Записывает в paste_params.tracks значение target_tracks
2408 Записывает в paste_params.time значение unreal.FrameTime( frame_number=unreal.FrameNumber(value=int(paste_frame)) )
2411 Записывает в paste_params.track_row_indices значение []
2412 Возвращает list(subsystem.paste_sections(paste_token, paste_params))
```

<a id="sym-2109509"></a>

## copy_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2416 · function

```
str copy_folders( folders: list[unreal.MovieSceneFolder], )
```

AST · строки 2416–2435

```
2419 Операция — """Copy one or more folders to the Sequencer clipboard.

    Args:
        folders: The folders to copy.

    Returns:
        The paste token string.
    """
2427 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2432 Записывает в result значение subsystem.copy_folders(folders)
2433 Если isinstance(result, tuple)
2434   Возвращает result[0]
2435 Возвращает result
```

<a id="sym-2109510"></a>

## paste_folders

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/toolsets/sequencer.py, строка 2439 · function

```
list[unreal.MovieSceneFolder] paste_folders( paste_token: str, sequence: unreal.LevelSequence, parent_folder: unreal.MovieSceneFolder | None = None, )
```

AST · строки 2439–2460

```
2444 Операция — """Paste folders from the clipboard into the sequence.

    Args:
        paste_token: Token from copy_folders, or empty string.
        sequence: Destination sequence.
        parent_folder: Optional folder to paste into (for nesting).

    Returns:
        List of newly-created folders.
    """
2454 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
2457 Записывает в paste_params значение unreal.MovieScenePasteFoldersParams()
2458 Записывает в paste_params.sequence значение sequence
2459 Записывает в paste_params.parent_folder значение parent_folder
2460 Возвращает list(subsystem.paste_folders(paste_token, paste_params))
```

<a id="sym-2109511"></a>

## setUpClass

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 16 · function

```
setUpClass(cls)
```

AST · строки 16–22

```
17 Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
18 Записывает в assets значение list(registry.get_assets_by_class( unreal.TopLevelAssetPath( '/Script/CommonConversationRuntime', 'ConversationDatabase')))
22 Записывает в cls._class_conv значение assets[0].get_asset() if len(assets) else None
```

<a id="sym-2109512"></a>

## _conv

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 25 · function

```
unreal.Object _conv(self)
```

AST · строки 25–29

```
26 Операция — """Get a conversation asset or skip the test"""
27 Если not self._class_conv
28   Вызывает self.skipTest('No ConversationDatabase found in asset registry')
29 Возвращает self._class_conv
```

<a id="sym-2109513"></a>

## test_list_entry_points

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 31 · function

```
test_list_entry_points(self)
```

AST · строки 31–39

```
32 Операция — """Entry points have valid tags and destination GUIDs."""
33 Записывает в entries значение ConversationTools.list_entry_points(self._conv)
34 Вызывает self.assertGreater(len(entries), 0)
35 Цикл — for entry in entries
36   Вызывает self.assertIsInstance(entry, unreal.ConversationEntryList)
37   Записывает в tag_text значение entry.entry_tag.export_text()
38   Вызывает self.assertIn('TagName=', tag_text)
39   Вызывает self.assertGreater(len(entry.destination_list), 0)
```

<a id="sym-2109514"></a>

## test_list_speakers

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 41 · function

```
test_list_speakers(self)
```

AST · строки 41–46

```
42 Операция — """Ensures list_speakers returns participant structs."""
43 Записывает в speakers значение ConversationTools.list_speakers(self._conv)
44 Цикл — for speaker in speakers
45   Вызывает self.assertIsInstance( speaker, unreal.CommonDialogueBankParticipant)
```

<a id="sym-2109515"></a>

## test_get_all_nodes

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 48 · function

```
test_get_all_nodes(self)
```

AST · строки 48–58

```
49 Операция — """All nodes are reachable and have valid GUIDs."""
50 Записывает в nodes значение ConversationTools.get_all_nodes(self._conv)
51 Записывает в guids значение ConversationTools.get_node_guids(self._conv)
52 Вызывает self.assertEqual(len(nodes), len(guids))
53 Вызывает self.assertGreater(len(nodes), 0)
54 Цикл — for node in nodes
55   Вызывает self.assertIsInstance(node, unreal.ConversationNode)
56   Вызывает self.assertNotEqual( node.compiled_node_guid.to_string(), _NULL_GUID.to_string())
```

<a id="sym-2109516"></a>

## test_get_node_guids

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 60 · function

```
test_get_node_guids(self)
```

AST · строки 60–66

```
61 Операция — """GUIDs are valid and non-empty."""
62 Записывает в guids значение ConversationTools.get_node_guids(self._conv)
63 Вызывает self.assertGreater(len(guids), 0)
64 Цикл — for guid in guids
65   Вызывает self.assertIsInstance(guid, unreal.Guid)
66   Вызывает self.assertNotEqual(guid.to_string(), _NULL_GUID.to_string())
```

<a id="sym-2109517"></a>

## test_get_node_by_guid

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 68 · function

```
test_get_node_by_guid(self)
```

AST · строки 68–76

```
69 Операция — """Lookup by GUID returns the correct node."""
70 Записывает в guids значение ConversationTools.get_node_guids(self._conv)
71 Записывает в node значение ConversationTools.get_node_by_guid( self._conv, guids[0])
73 Вызывает self.assertIsInstance(node, unreal.ConversationNode)
74 Вызывает self.assertEqual( node.compiled_node_guid.to_string(), guids[0].to_string())
```

<a id="sym-2109518"></a>

## test_get_node_connections

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 78 · function

```
test_get_node_connections(self)
```

AST · строки 78–90

```
79 Операция — """Entry point node has valid outgoing connections."""
80 Записывает в entries значение ConversationTools.list_entry_points(self._conv)
81 Записывает в entry_guid значение entries[0].destination_list[0]
82 Записывает в node значение ConversationTools.get_node_by_guid( self._conv, entry_guid)
84 Вызывает self.assertIsInstance(node, unreal.ConversationNodeWithLinks)
85 Записывает в connections значение ConversationTools.get_node_connections(node)
86 Вызывает self.assertGreater(len(connections), 0)
87 Цикл — for connection in connections
88   Вызывает self.assertIsInstance(connection, unreal.Guid)
89   Вызывает self.assertNotEqual( connection.to_string(), _NULL_GUID.to_string())
```

<a id="sym-2109519"></a>

## test_get_sub_nodes

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 92 · function

```
test_get_sub_nodes(self)
```

AST · строки 92–107

```
93 Операция — """Task nodes with sub-nodes return valid UObjects."""
94 Записывает в found значение False
95 Цикл — for node in ConversationTools.get_all_nodes(self._conv)
96   Если not isinstance(node, unreal.ConversationTaskNode)
97     Переходит к следующей итерации — continue
98   Записывает в sub_nodes значение ConversationTools.get_sub_nodes(node)
99   Если not sub_nodes
100     Переходит к следующей итерации — continue
101   Записывает в found значение True
102   Цикл — for sub_node in sub_nodes
103     Вызывает self.assertIsInstance( sub_node, unreal.ConversationSubNode)
105     Вызывает self.assertTrue(sub_node.get_name())
106   Выходит из ближайшего цикла или switch — break
107 Вызывает self.assertTrue(found, 'No task node with sub-nodes found.')
```

<a id="sym-2109520"></a>

## test_direct_property_access

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/tests/test_conversation.py, строка 109 · function

```
test_direct_property_access(self)
```

AST · строки 109–112

```
110 Операция — """BlueprintReadOnly properties are directly accessible."""
111 Вызывает self.assertGreater(len(list(self._conv.entry_tags)), 0)
112 Вызывает self.assertIsNotNone(self._conv.reachable_node_map)
```

<a id="sym-2109521"></a>

## list_entry_points

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/toolsets/conversation.py, строка 14 · function

```
list[unreal.ConversationEntryList] list_entry_points(conversation: unreal.ConversationDatabase)
```

AST · строки 14–22

```
15 Операция — """Returns entry points (FConversationEntryList structs).

    Args:
        conversation: The ConversationDatabase asset.
    Returns:
        A list of FConversationEntryList structs.
    """
22 Возвращает list(conversation.entry_tags)
```

<a id="sym-2109522"></a>

## list_speakers

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/toolsets/conversation.py, строка 26 · function

```
list[unreal.CommonDialogueBankParticipant] list_speakers(conversation: unreal.ConversationDatabase)
```

AST · строки 26–34

```
27 Операция — """Returns speaker/participant information.

    Args:
        conversation: The ConversationDatabase asset.
    Returns:
        A list of FCommonDialogueBankParticipant structs.
    """
34 Возвращает list(conversation.speakers)
```

<a id="sym-2109523"></a>

## get_all_nodes

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/toolsets/conversation.py, строка 38 · function

```
list[unreal.ConversationNode] get_all_nodes(conversation: unreal.ConversationDatabase)
```

AST · строки 38–50

```
39 Операция — """Returns all reachable nodes in the conversation.

    Use ObjectTools.get_class and get_properties on each node
    to inspect type and properties. Each node's GUID is
    available via its compiled_node_guid attribute.

    Args:
        conversation: The ConversationDatabase asset.
    Returns:
        A list of UConversationNode UObjects.
    """
50 Возвращает [n for n in conversation.reachable_node_map.values() if n is not None]
```

<a id="sym-2109524"></a>

## get_node_guids

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/toolsets/conversation.py, строка 54 · function

```
list[unreal.Guid] get_node_guids(conversation: unreal.ConversationDatabase)
```

AST · строки 54–64

```
55 Операция — """Returns GUIDs of all reachable nodes, in map iteration order.

    Use with get_node_by_guid to look up specific nodes.

    Args:
        conversation: The ConversationDatabase asset.
    Returns:
        A list of FGuid structs.
    """
64 Возвращает [g for g, n in conversation.reachable_node_map.items() if n is not None]
```

<a id="sym-2109525"></a>

## get_node_by_guid

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/toolsets/conversation.py, строка 68 · function

```
unreal.ConversationNode get_node_by_guid(conversation: unreal.ConversationDatabase, guid: unreal.Guid)
```

AST · строки 68–81

```
69 Операция — """Returns a conversation node by its GUID.

    Args:
        conversation: The ConversationDatabase asset.
        guid: The GUID (from get_node_guids or entry_points).
    Returns:
        The UConversationNode.
    """
77 Записывает в guid_str значение guid.to_string()
78 Цикл — for g, node in conversation.reachable_node_map.items()
79   Если g.to_string() == guid_str and node is not None
80     Возвращает node
81 Выбрасывает исключение — raise RuntimeError(f'Node with GUID {guid_str} not found.')
```

<a id="sym-2109526"></a>

## get_node_connections

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/toolsets/conversation.py, строка 85 · function

```
list[unreal.Guid] get_node_connections(node: unreal.ConversationNodeWithLinks)
```

AST · строки 85–93

```
86 Операция — """Returns output connection GUIDs for a conversation node.

    Args:
        node: The conversation node to query.
    Returns:
        A list of FGuid output connections.
    """
93 Возвращает list(node.output_connections)
```

<a id="sym-2109527"></a>

## get_sub_nodes

Plugins/Experimental/Toolsets/ConversationToolset/Content/Python/conversation_toolset/toolsets/conversation.py, строка 97 · function

```
list[unreal.ConversationSubNode] get_sub_nodes(node: unreal.ConversationTaskNode)
```

AST · строки 97–105

```
98 Операция — """Returns sub-nodes (requirements, choices) attached to a task node.

    Args:
        node: The conversation task node to query.
    Returns:
        A list of UConversationSubNode UObjects.
    """
105 Возвращает list(node.sub_nodes)
```

<a id="sym-2109528"></a>

## test_get_label

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 18 · function

```
test_get_label(self)
```

AST · строки 18–21

```
19 Операция — """Ensures we can set and get actor labels"""
20 В контексте — with create_actor() as test_actor
21   Вызывает self.assertEqual(ActorTools.get_label(test_actor), 'test_actor')
```

<a id="sym-2109529"></a>

## test_set_label

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 23 · function

```
test_set_label(self)
```

AST · строки 23–28

```
24 Операция — """Ensures we can set and get actor labels"""
25 В контексте — with create_actor() as test_actor
26   Записывает в label значение 'test_name'
27   Вызывает self.assertTrue(ActorTools.set_label(test_actor, label))
28   Вызывает self.assertEqual(label, test_actor.get_actor_label())
```

<a id="sym-2109530"></a>

## test_get_root_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 30 · function

```
test_get_root_component(self)
```

AST · строки 30–36

```
31 Операция — """Ensures we can get the root component of an actor."""
32 В контексте — with create_actor() as test_actor
33   Записывает в root значение ActorTools.get_root_component(test_actor)
34   Вызывает self.assertIsNotNone(root)
35   Вызывает self.assertIsInstance(root, unreal.SceneComponent)
36   Вызывает self.assertEqual(root, test_actor.root_component)
```

<a id="sym-2109531"></a>

## test_get_component_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 38 · function

```
test_get_component_actor(self)
```

AST · строки 38–43

```
39 Операция — """Ensures we can get the owning actor for a scene instance component."""
40 В контексте — with create_actor() as test_actor
41   Записывает в component значение ActorTools.add_component( test_actor, unreal.PointLightComponent.static_class(), 'TestLight')
43   Вызывает self.assertEqual(ActorTools.get_component_actor(component), test_actor)
```

<a id="sym-2109532"></a>

## test_get_component_actor_none

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 45 · function

```
test_get_component_actor_none(self)
```

AST · строки 45–49

```
46 Операция — """Ensures attempt to get owning actor for un-owned component errors."""
47 Записывает в component значение unreal.PointLightComponent()
48 В контексте — with self.assertToolRaisesRuntimeError()
49   Записывает в _ значение ActorTools.get_component_actor(component)
```

<a id="sym-2109533"></a>

## test_get_component_actor_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 51 · function

```
test_get_component_actor_blueprint(self)
```

AST · строки 51–59

```
52 Операция — """Ensures we can get the owning actor for a blueprint component."""
53 В контексте — with create_temp_folder() as test_folder
54   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
56   Записывает в component значение ActorTools.add_component( blueprint, unreal.PointLightComponent.static_class(), 'TestLight')
58   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
59   Вызывает self.assertEqual(ActorTools.get_component_actor(component), actor)
```

<a id="sym-2109534"></a>

## test_add_and_get_tags

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 61 · function

```
test_add_and_get_tags(self)
```

AST · строки 61–68

```
62 Операция — """Ensures added tags are visible via get_tags and has_tag."""
63 В контексте — with create_actor() as test_actor
64   Вызывает self.assertEqual(ActorTools.get_tags(test_actor), [])
65   Вызывает self.assertFalse(ActorTools.has_tag(test_actor, 'mytag'))
66   Вызывает ActorTools.add_tag(test_actor, 'mytag')
67   Вызывает self.assertIn('mytag', ActorTools.get_tags(test_actor))
68   Вызывает self.assertTrue(ActorTools.has_tag(test_actor, 'mytag'))
```

<a id="sym-2109535"></a>

## test_add_tag_duplicate_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 70 · function

```
test_add_tag_duplicate_raises(self)
```

AST · строки 70–75

```
71 Операция — """Ensures add_tag raises when the tag is already present."""
72 В контексте — with create_actor() as test_actor
73   Вызывает ActorTools.add_tag(test_actor, 'mytag')
74   В контексте — with self.assertToolRaisesRuntimeError()
75     Вызывает ActorTools.add_tag(test_actor, 'mytag')
```

<a id="sym-2109536"></a>

## test_remove_tag

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 77 · function

```
test_remove_tag(self)
```

AST · строки 77–83

```
78 Операция — """Ensures remove_tag removes a tag and it is no longer visible."""
79 В контексте — with create_actor() as test_actor
80   Вызывает ActorTools.add_tag(test_actor, 'mytag')
81   Вызывает ActorTools.remove_tag(test_actor, 'mytag')
82   Вызывает self.assertNotIn('mytag', ActorTools.get_tags(test_actor))
83   Вызывает self.assertFalse(ActorTools.has_tag(test_actor, 'mytag'))
```

<a id="sym-2109537"></a>

## test_remove_tag_not_found_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 85 · function

```
test_remove_tag_not_found_raises(self)
```

AST · строки 85–89

```
86 Операция — """Ensures remove_tag raises when the tag does not exist."""
87 В контексте — with create_actor() as test_actor
88   В контексте — with self.assertToolRaisesRuntimeError()
89     Вызывает ActorTools.remove_tag(test_actor, 'missing')
```

<a id="sym-2109538"></a>

## test_get_tags_multiple

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 91 · function

```
test_get_tags_multiple(self)
```

AST · строки 91–97

```
92 Операция — """Ensures get_tags returns all added tags."""
93 В контексте — with create_actor() as test_actor
94   Вызывает ActorTools.add_tag(test_actor, 'alpha')
95   Вызывает ActorTools.add_tag(test_actor, 'beta')
96   Вызывает ActorTools.add_tag(test_actor, 'gamma')
97   Вызывает self.assertEqual(ActorTools.get_tags(test_actor), ['alpha', 'beta', 'gamma'])
```

<a id="sym-2109539"></a>

## test_get_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 99 · function

```
test_get_transform(self)
```

AST · строки 99–105

```
100 Операция — """Ensures we can set and get actor transforms."""
101 В контексте — with create_actor() as test_actor
102   Записывает в translation значение unreal.Vector(1, 2, 3)
103   Вызывает test_actor.set_actor_location(translation, False, True)
104   Записывает в new_transform значение ActorTools.get_actor_transform(test_actor)
105   Вызывает self.assertEqual(new_transform.translation, translation)
```

<a id="sym-2109540"></a>

## test_set_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 107 · function

```
test_set_transform(self)
```

AST · строки 107–112

```
108 Операция — """Ensures we can set and get actor transforms."""
109 В контексте — with create_actor() as test_actor
110   Записывает в new_transform значение unreal.Transform(unreal.Vector(1, 2, 3))
111   Вызывает self.assertTrue(ActorTools.set_actor_transform(test_actor, new_transform))
112   Вызывает self.assertEqual(test_actor.get_actor_location(), new_transform.translation)
```

<a id="sym-2109541"></a>

## test_set_and_get_transform_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 114 · function

```
test_set_and_get_transform_blueprint(self)
```

AST · строки 114–123

```
115 Операция — """Ensures set/get_actor_transform round-trips on a blueprint actor's default."""
116 В контексте — with create_temp_folder() as test_folder
117   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
119   Записывает в cdo значение BlueprintTools.get_default_object(blueprint)
120   Записывает в new_transform значение unreal.Transform(unreal.Vector(11, 22, 33))
121   Вызывает self.assertTrue(ActorTools.set_actor_transform(cdo, new_transform))
122   Записывает в actual значение ActorTools.get_actor_transform(cdo)
123   Вызывает self.assertEqual(actual.translation, new_transform.translation)
```

<a id="sym-2109542"></a>

## test_look_at_scene

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 125 · function

```
test_look_at_scene(self)
```

AST · строки 125–131

```
126 Операция — """Ensures look_at produces correct yaw and pitch for a scene actor."""
127 В контексте — with create_actor(transform=unreal.Transform(unreal.Vector(0, 0, 400))) as actor
128   Вызывает ActorTools.look_at(actor, unreal.Vector(100, 0, 100))
129   Записывает в rot значение ActorTools.get_actor_transform(actor).rotation.rotator()
130   Вызывает self.assertAlmostEqual(rot.yaw, 0.0, delta=0.1)
131   Вызывает self.assertAlmostEqual(rot.pitch, -71.57, delta=0.1)
```

<a id="sym-2109543"></a>

## test_look_at_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 133 · function

```
test_look_at_blueprint(self)
```

AST · строки 133–142

```
134 Операция — """Ensures look_at updates a blueprint actor's default rotation."""
135 В контексте — with create_temp_folder() as test_folder
136   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
138   Записывает в cdo значение BlueprintTools.get_default_object(blueprint)
139   Вызывает ActorTools.look_at(cdo, unreal.Vector(0, 100, -100))
140   Записывает в rot значение ActorTools.get_actor_transform(cdo).rotation.rotator()
141   Вызывает self.assertAlmostEqual(rot.yaw, 90.0, delta=0.1)
142   Вызывает self.assertAlmostEqual(rot.pitch, -45.0, delta=0.1)
```

<a id="sym-2109544"></a>

## test_get_parent_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 144 · function

```
test_get_parent_component(self)
```

AST · строки 144–153

```
145 Операция — """Ensures we can get a component's parent component in a scene."""
146 В контексте — with create_actor() as test_actor, create_actor('parent') as parent_actor
147   Вызывает test_actor.attach_to_component( parent_actor.root_component, unreal.Name(), unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD)
151   Вызывает self.assertEqual( ActorTools.get_parent_component(test_actor.root_component), parent_actor.root_component)
```

<a id="sym-2109545"></a>

## test_get_parent_component_no_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 155 · function

```
test_get_parent_component_no_parent(self)
```

AST · строки 155–158

```
156 Операция — """Ensures get_parent_component returns None when the component has no parent."""
157 В контексте — with create_actor() as test_actor
158   Вызывает self.assertIsNone(ActorTools.get_parent_component(test_actor.root_component))
```

<a id="sym-2109546"></a>

## test_set_parent_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 160 · function

```
test_set_parent_component(self)
```

AST · строки 160–165

```
161 Операция — """Ensures we can attach an actor's root to another actor's component."""
162 В контексте — with create_actor() as test_actor, create_actor('parent') as parent_actor
163   Вызывает self.assertTrue( ActorTools.set_parent_component(test_actor.root_component, parent_actor.root_component))
165   Вызывает self.assertEqual(test_actor.get_attach_parent_actor(), parent_actor)
```

<a id="sym-2109547"></a>

## test_set_parent_component_instance_root_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 167 · function

```
test_set_parent_component_instance_root_raises(self)
```

AST · строки 167–173

```
168 Операция — """Ensures set_parent_component raises when reparenting a root to a component in the same actor."""
169 В контексте — with create_actor() as test_actor
170   Записывает в child значение ActorTools.add_component( test_actor, unreal.SceneComponent.static_class(), 'Child')
172   В контексте — with self.assertToolRaisesRuntimeError()
173     Вызывает ActorTools.set_parent_component(test_actor.root_component, child)
```

<a id="sym-2109548"></a>

## test_set_parent_world

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 175 · function

```
test_set_parent_world(self)
```

AST · строки 175–182

```
176 Операция — """Ensures we can detach a component from its parent."""
177 В контексте — with create_actor() as test_actor, create_actor('parent') as parent_actor
178   Вызывает test_actor.attach_to_actor( parent_actor, unreal.Name(), unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD)
181   Вызывает self.assertTrue(ActorTools.set_parent_component(test_actor.root_component, None))
182   Вызывает self.assertEqual(test_actor.get_attach_parent_actor(), None)
```

<a id="sym-2109549"></a>

## test_get_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 184 · function

```
test_get_bounds(self)
```

AST · строки 184–190

```
185 Операция — """Ensures we can get actor bounds."""
186 В контексте — with create_actor() as test_actor
187   Записывает в expected значение unreal.Box(unreal.Vector(-128.0, -128.0, -128.0), unreal.Vector(128.0, 128.0, 128.0))
188   Записывает в bounds значение ActorTools.get_actor_bounds(test_actor)
189   Вызывает self.assertEqual(bounds.min, expected.min)
190   Вызывает self.assertEqual(bounds.max, expected.max)
```

<a id="sym-2109550"></a>

## test_get_components

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 192 · function

```
test_get_components(self)
```

AST · строки 192–199

```
193 Операция — """Ensures we can get all components."""
194 В контексте — with create_actor() as test_actor
195   Записывает в expected значение test_actor.get_components_by_class()
196   Записывает в components значение ActorTools.get_components(test_actor)
197   Вызывает self.assertEqual(len(expected), len(components))
198   Цикл — for i in range(len(expected))
199     Вызывает self.assertEqual(components[i], expected[i])
```

<a id="sym-2109551"></a>

## test_get_components_filtered

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 201 · function

```
test_get_components_filtered(self)
```

AST · строки 201–209

```
202 Операция — """Ensures we can get components filtered by class."""
203 В контексте — with create_actor() as test_actor
204   Записывает в filter_class значение unreal.BillboardComponent.static_class()
205   Записывает в expected значение test_actor.get_components_by_class(filter_class)
206   Записывает в components значение ActorTools.get_components(test_actor, filter_class)
207   Вызывает self.assertEqual(len(expected), len(components))
208   Цикл — for i in range(len(expected))
209     Вызывает self.assertEqual(components[i], expected[i])
```

<a id="sym-2109552"></a>

## test_get_components_blueprint_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 211 · function

```
test_get_components_blueprint_actor(self)
```

AST · строки 211–220

```
212 Операция — """Ensures get_components returns components when the actor is a blueprint default object."""
213 В контексте — with create_temp_folder() as test_folder
214   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
216   Вызывает ActorTools.add_component( blueprint, unreal.PointLightComponent.static_class(), 'TestLight')
218   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
219   Записывает в components значение ActorTools.get_components(actor)
220   Вызывает self.assertTrue(any(isinstance(c, unreal.PointLightComponent) for c in components))
```

<a id="sym-2109553"></a>

## test_get_components_filtered_blueprint_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 222 · function

```
test_get_components_filtered_blueprint_actor(self)
```

AST · строки 222–235

```
223 Операция — """Ensures get_components correctly filters by type for a blueprint default object."""
224 В контексте — with create_temp_folder() as test_folder
225   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
227   Вызывает ActorTools.add_component( blueprint, unreal.PointLightComponent.static_class(), 'TestLight')
229   Вызывает ActorTools.add_component( blueprint, unreal.BrainComponent.static_class(), 'TestBrain')
231   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
232   Записывает в filter_class значение unreal.PointLightComponent.static_class()
233   Записывает в components значение ActorTools.get_components(actor, filter_class)
234   Вызывает self.assertEqual(len(components), 1)
235   Вызывает self.assertIsInstance(components[0], unreal.PointLightComponent)
```

<a id="sym-2109554"></a>

## test_add_scene_component_to_actor_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 237 · function

```
test_add_scene_component_to_actor_instance(self)
```

AST · строки 237–246

```
238 Операция — """Ensures we can add scene components to actor instances."""
239 В контексте — with create_actor() as test_actor
240   Записывает в name значение 'TestLight'
241   Записывает в new_component значение ActorTools.add_component( test_actor, unreal.PointLightComponent.static_class(), name)
243   Вызывает self.assertIsInstance(new_component, unreal.PointLightComponent)
244   Вызывает self.assertEqual(new_component.get_name(), name)
245   Вызывает self.assertEqual( new_component.get_attach_parent(), test_actor.root_component)
```

<a id="sym-2109555"></a>

## test_add_non_scene_component_to_actor_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 248 · function

```
test_add_non_scene_component_to_actor_instance(self)
```

AST · строки 248–255

```
249 Операция — """Ensures we can add basic components to actor instances."""
250 В контексте — with create_actor() as test_actor
251   Записывает в name значение 'TestComponent'
252   Записывает в new_component значение ActorTools.add_component( test_actor, unreal.BrainComponent.static_class(), name)
254   Вызывает self.assertIsInstance(new_component, unreal.BrainComponent)
255   Вызывает self.assertEqual(new_component.get_name(), name)
```

<a id="sym-2109556"></a>

## test_add_component_no_construction_script_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 257 · function

```
test_add_component_no_construction_script_raises(self)
```

AST · строки 257–283

```
258 Операция — """Ensures add_component raises (not crashes) when the SCS reports a failure.

    A Blueprint with no SimpleConstructionScript (e.g. a const, level-script, interface,
    macro, or function-library Blueprint) used to trip a fatal assert inside
    USubobjectDataSubsystem::AddNewSubobject. The subsystem now returns a FailReason,
    which add_component must surface as a RuntimeError.

    Such a Blueprint can't be built from Python (BlueprintType isn't script-settable,
    no const Actor class exists, and the level-blueprint getter isn't exposed), so the
    subsystem is wrapped to keep resolution real while forcing the add to report a
    failure -- the only seam that needs faking to exercise the FailReason path.
    """
270 В контексте — with create_actor() as test_actor
271   Записывает в real_sds значение ActorTools._sds()
273   Вложенное определение — class _FailingSds:
280   В контексте — with patch.object(ActorTools, '_sds', return_value=_FailingSds())
281     В контексте — with self.assertToolRaisesRuntimeError()
282       Вызывает ActorTools.add_component( test_actor, unreal.BrainComponent.static_class(), 'TestComponent')
```

<a id="sym-2109557"></a>

## __getattr__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 274 · function

```
__getattr__(self, name)
```

AST · строки 274–275

```
275 Возвращает getattr(real_sds, name)
```

<a id="sym-2109558"></a>

## add_new_subobject

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 277 · function

```
add_new_subobject(self, _params)
```

AST · строки 277–278

```
278 Возвращает unreal.SubobjectDataHandle(), unreal.Text('forced SCS failure')
```

<a id="sym-2109559"></a>

## test_add_scene_component_to_component_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 285 · function

```
test_add_scene_component_to_component_instance(self)
```

AST · строки 285–296

```
286 Операция — """Ensures we can add components to a component in the scene."""
287 В контексте — with create_actor() as test_actor
288   Записывает в base_component значение ActorTools.add_component( test_actor, unreal.SceneComponent.static_class(), 'Root')
290   Записывает в name значение 'TestLight'
291   Записывает в new_component значение ActorTools.add_component( base_component, unreal.PointLightComponent.static_class(), name)
293   Вызывает self.assertIsInstance(new_component, unreal.PointLightComponent)
294   Вызывает self.assertEqual(new_component.get_name(), name)
295   Вызывает self.assertEqual( new_component.get_attach_parent(), base_component)
```

<a id="sym-2109560"></a>

## test_remove_component_from_actor_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 298 · function

```
test_remove_component_from_actor_instance(self)
```

AST · строки 298–304

```
299 Операция — """Ensures we can remove a component from an actor instance."""
300 В контексте — with create_actor() as test_actor
301   Записывает в new_component значение ActorTools.add_component( test_actor, unreal.PointLightComponent.static_class(), 'TestLight')
303   Вызывает self.assertTrue(ActorTools.remove_component(new_component))
304   Вызывает self.assertNotIn(new_component, ActorTools.get_components(test_actor))
```

<a id="sym-2109561"></a>

## test_remove_component_from_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 306 · function

```
test_remove_component_from_blueprint(self)
```

AST · строки 306–315

```
307 Операция — """Ensures we can remove a component from an actor blueprint."""
308 В контексте — with create_temp_folder() as test_folder
309   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
311   Записывает в new_component значение ActorTools.add_component( blueprint, unreal.PointLightComponent.static_class(), 'TestLight')
313   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
314   Вызывает self.assertTrue(ActorTools.remove_component(new_component))
315   Вызывает self.assertNotIn(new_component, ActorTools.get_components(actor))
```

<a id="sym-2109562"></a>

## test_add_scene_component_to_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 317 · function

```
test_add_scene_component_to_blueprint(self)
```

AST · строки 317–326

```
318 Операция — """Ensures we can add scene components to actor blueprints."""
319 В контексте — with create_temp_folder() as test_folder
320   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
322   Записывает в name значение 'TestLight'
323   Записывает в new_component значение ActorTools.add_component( blueprint, unreal.PointLightComponent.static_class(), name)
325   Вызывает self.assertIsInstance(new_component, unreal.PointLightComponent)
326   Вызывает self.assertIn(name, new_component.get_name())
```

<a id="sym-2109563"></a>

## test_add_non_scene_component_to_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 328 · function

```
test_add_non_scene_component_to_blueprint(self)
```

AST · строки 328–337

```
329 Операция — """Ensures we can add non-scene components to actor blueprints."""
330 В контексте — with create_temp_folder() as test_folder
331   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
333   Записывает в name значение 'TestComponent'
334   Записывает в new_component значение ActorTools.add_component( blueprint, unreal.BrainComponent.static_class(), name)
336   Вызывает self.assertIsInstance(new_component, unreal.BrainComponent)
337   Вызывает self.assertIn(name, new_component.get_name())
```

<a id="sym-2109564"></a>

## test_add_scene_component_to_blueprint_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 339 · function

```
test_add_scene_component_to_blueprint_actor(self)
```

AST · строки 339–349

```
340 Операция — """Ensures we can add scene components to actors in blueprints."""
341 В контексте — with create_temp_folder() as test_folder
342   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
344   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
345   Записывает в name значение 'TestLight'
346   Записывает в new_component значение ActorTools.add_component( actor, unreal.PointLightComponent.static_class(), name)
348   Вызывает self.assertIsInstance(new_component, unreal.PointLightComponent)
349   Вызывает self.assertIn(name, new_component.get_name())
```

<a id="sym-2109565"></a>

## test_add_non_scene_component_to_blueprint_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 351 · function

```
test_add_non_scene_component_to_blueprint_actor(self)
```

AST · строки 351–361

```
352 Операция — """Ensures we can add scene components to actors in blueprints."""
353 В контексте — with create_temp_folder() as test_folder
354   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
356   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
357   Записывает в name значение 'TestComponent'
358   Записывает в new_component значение ActorTools.add_component( actor, unreal.BrainComponent.static_class(), name)
360   Вызывает self.assertIsInstance(new_component, unreal.BrainComponent)
361   Вызывает self.assertIn(name, new_component.get_name())
```

<a id="sym-2109566"></a>

## test_add_scene_component_to_blueprint_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 363 · function

```
test_add_scene_component_to_blueprint_component(self)
```

AST · строки 363–375

```
364 Операция — """Ensures we can add scene components to actor blueprints."""
365 В контексте — with create_temp_folder() as test_folder
366   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
368   Записывает в parent_component значение ActorTools.add_component( blueprint, unreal.PointLightComponent.static_class(), 'ParentLight')
370   Вызывает self.assertIsInstance(parent_component, unreal.PointLightComponent)
371   Записывает в name значение 'TestLight'
372   Записывает в child_component значение ActorTools.add_component( parent_component, unreal.PointLightComponent.static_class(), name)
374   Вызывает self.assertIsInstance(child_component, unreal.PointLightComponent)
375   Вызывает self.assertIn(name, child_component.get_name())
```

<a id="sym-2109567"></a>

## test_get_parent_component_blueprint_default

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 378 · function

```
test_get_parent_component_blueprint_default(self)
```

AST · строки 378–386

```
379 Операция — """Ensures get_parent_component returns None for the root component of a blueprint CDO."""
380 В контексте — with create_temp_folder() as test_folder
381   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
383   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
384   Записывает в root значение ActorTools.get_root_component(actor)
385   Вызывает self.assertIsNotNone(root)
386   Вызывает self.assertIsNone(ActorTools.get_parent_component(root))
```

<a id="sym-2109568"></a>

## test_set_parent_component_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 388 · function

```
test_set_parent_component_blueprint(self)
```

AST · строки 388–399

```
389 Операция — """Ensures we can reparent a blueprint actor's root to another component."""
390 В контексте — with create_temp_folder() as test_folder
391   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
393   Записывает в parent_comp значение ActorTools.add_component( blueprint, unreal.SceneComponent.static_class(), 'ParentComp')
395   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
396   Вызывает self.assertTrue(ActorTools.set_parent_component( ActorTools.get_root_component(actor), parent_comp))
398   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
399   Вызывает self.assertIn('ParentComp', ActorTools.get_root_component(actor).get_name())
```

<a id="sym-2109569"></a>

## test_set_parent_component_blueprint_removes_default_scene_root

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 401 · function

```
test_set_parent_component_blueprint_removes_default_scene_root(self)
```

AST · строки 401–412

```
402 Операция — """Ensures promoting a component to root removes the DefaultSceneRoot automatically."""
403 В контексте — with create_temp_folder() as test_folder
404   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
406   Записывает в new_root значение ActorTools.add_component( blueprint, unreal.SceneComponent.static_class(), 'NewRoot')
408   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
409   Вызывает ActorTools.set_parent_component(ActorTools.get_root_component(actor), new_root)
410   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
411   Вызывает self.assertEqual(len(ActorTools.get_components(actor)), 1)
412   Вызывает self.assertIn('NewRoot', ActorTools.get_root_component(actor).get_name())
```

<a id="sym-2109570"></a>

## test_set_parent_component_blueprint_cross_actor_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 414 · function

```
test_set_parent_component_blueprint_cross_actor_raises(self)
```

AST · строки 414–425

```
415 Операция — """Ensures set_parent_component raises when the parent belongs to a different actor."""
416 В контексте — with create_temp_folder() as test_folder
417   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
419   Записывает в other_blueprint значение BlueprintTools.create( test_folder, 'other', unreal.Actor.static_class())
421   Записывает в other_component значение ActorTools.add_component( other_blueprint, unreal.SceneComponent.static_class(), 'OtherComp')
423   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
424   В контексте — with self.assertToolRaisesRuntimeError()
425     Вызывает ActorTools.set_parent_component(ActorTools.get_root_component(actor), other_component)
```

<a id="sym-2109571"></a>

## test_set_parent_component_blueprint_reparent_to_existing_root

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 427 · function

```
test_set_parent_component_blueprint_reparent_to_existing_root(self)
```

AST · строки 427–453

```
428 Операция — """Ensures a non-root component can be reparented under the current scene root.

    Regression: previously this routed through MakeNewSceneRoot, which self-parented
    the existing root when promoting it to itself and tripped an ensure in
    GetActorRootHandle.
    """
434 В контексте — with create_temp_folder() as test_folder
435   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
437   Записывает в new_root значение ActorTools.add_component( blueprint, unreal.SceneComponent.static_class(), 'NewRoot')
439   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
440   Вызывает ActorTools.set_parent_component(ActorTools.get_root_component(actor), new_root)
441   Записывает в child значение ActorTools.add_component( blueprint, unreal.SceneComponent.static_class(), 'Child')
443   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
444   Записывает в new_root значение next( c for c in ActorTools.get_components(actor) if 'NewRoot' in c.get_name())
446   Записывает в child значение next(c for c in ActorTools.get_components(actor) if 'Child' in c.get_name())
447   Вызывает self.assertTrue(ActorTools.set_parent_component(child, new_root))
448   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
449   Записывает в child значение next(c for c in ActorTools.get_components(actor) if 'Child' in c.get_name())
450   Записывает в new_root значение next( c for c in ActorTools.get_components(actor) if 'NewRoot' in c.get_name())
452   Вызывает self.assertEqual(ActorTools.get_parent_component(child), new_root)
453   Вызывает self.assertIn('NewRoot', ActorTools.get_root_component(actor).get_name())
```

<a id="sym-2109572"></a>

## test_set_parent_component_blueprint_reparent_between_components

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 455 · function

```
test_set_parent_component_blueprint_reparent_between_components(self)
```

AST · строки 455–475

```
456 Операция — """Ensures a non-root component can be reparented under another non-root component."""
457 В контексте — with create_temp_folder() as test_folder
458   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
460   Записывает в sibling_a значение ActorTools.add_component( blueprint, unreal.SceneComponent.static_class(), 'SiblingA')
462   Записывает в sibling_b значение ActorTools.add_component( blueprint, unreal.SceneComponent.static_class(), 'SiblingB')
464   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
465   Записывает в sibling_a значение next( c for c in ActorTools.get_components(actor) if 'SiblingA' in c.get_name())
467   Записывает в sibling_b значение next( c for c in ActorTools.get_components(actor) if 'SiblingB' in c.get_name())
469   Вызывает self.assertTrue(ActorTools.set_parent_component(sibling_b, sibling_a))
470   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
471   Записывает в sibling_a значение next( c for c in ActorTools.get_components(actor) if 'SiblingA' in c.get_name())
473   Записывает в sibling_b значение next( c for c in ActorTools.get_components(actor) if 'SiblingB' in c.get_name())
475   Вызывает self.assertEqual(ActorTools.get_parent_component(sibling_b), sibling_a)
```

<a id="sym-2109573"></a>

## test_set_parent_component_blueprint_non_reparentable_root_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 477 · function

```
test_set_parent_component_blueprint_non_reparentable_root_raises(self)
```

AST · строки 477–495

```
478 Операция — """Ensures promoting a non-reparentable component to root raises instead of crashing.

    Regression for UE-380915: a blueprint's root was promoted to an inherited/native
    component that cannot be reparented. This routed through MakeNewSceneRoot, which
    asserts on DroppedNewSceneRootData->CanReparent() and crashed the editor. The tool
    should now raise a clean error. DefaultPawn provides a native, non-root scene
    component (its MeshComponent) that cannot be reparented.
    """
486 В контексте — with create_temp_folder() as test_folder
487   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.DefaultPawn.static_class())
489   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
490   Записывает в root значение ActorTools.get_components(actor, unreal.SphereComponent.static_class())
491   Записывает в mesh значение ActorTools.get_components(actor, unreal.StaticMeshComponent.static_class())
492   Вызывает self.assertTrue(root, 'DefaultPawn should have a native SphereComponent root.')
493   Вызывает self.assertTrue(mesh, 'DefaultPawn should have a native, non-root MeshComponent.')
494   В контексте — with self.assertToolRaisesRuntimeError()
495     Вызывает ActorTools.set_parent_component(root[0], mesh[0])
```

<a id="sym-2109574"></a>

## test_set_parent_component_blueprint_self_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_actor.py, строка 497 · function

```
test_set_parent_component_blueprint_self_raises(self)
```

AST · строки 497–505

```
498 Операция — """Ensures set_parent_component raises when component and parent are the same."""
499 В контексте — with create_temp_folder() as test_folder
500   Записывает в blueprint значение BlueprintTools.create( test_folder, 'test', unreal.Actor.static_class())
502   Записывает в component значение ActorTools.add_component( blueprint, unreal.SceneComponent.static_class(), 'Comp')
504   В контексте — with self.assertToolRaisesRuntimeError()
505     Вызывает ActorTools.set_parent_component(component, component)
```

<a id="sym-2109575"></a>

## test_create_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 19 · function

```
test_create_folder(self)
```

AST · строки 19–24

```
20 Операция — """Ensures we can create and delete a folder"""
21 В контексте — with create_temp_folder() as test_folder
22   Записывает в folder_name значение f'{test_folder}test/'
23   Вызывает self.assertTrue(AssetTools.create_folder(folder_name))
24   Вызывает self.assertTrue(AssetTools.exists(folder_name))
```

<a id="sym-2109576"></a>

## test_list_folders

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 26 · function

```
test_list_folders(self)
```

AST · строки 26–34

```
27 Операция — """Ensures that we can list folders"""
28 В контексте — with create_temp_folder() as test_folder
29   Записывает в folder_name значение f'{test_folder}test/'
30   Вызывает AssetTools.create_folder(folder_name)
31   Записывает в subfolder_name значение f'{folder_name}sub/'
32   Вызывает AssetTools.create_folder(subfolder_name)
33   Записывает в folders значение AssetTools.list_folders(test_folder)
34   Вызывает self.assertSequenceEqual(folders, [folder_name, subfolder_name])
```

<a id="sym-2109577"></a>

## test_duplicate_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 36 · function

```
test_duplicate_folder(self)
```

AST · строки 36–49

```
37 Операция — """Ensures that we can duplicate folders"""
38 В контексте — with create_temp_folder() as test_folder
39   Записывает в folder_name значение f'{test_folder}test/'
40   Вызывает AssetTools.create_folder(folder_name)
41   Записывает в subfolder_name значение f'{folder_name}sub/'
42   Вызывает AssetTools.create_folder(subfolder_name)
43   Вызывает DataAssetTools.create(subfolder_name, 'test', unreal.InputAction.static_class())
45   Записывает в dupe_name значение f'{test_folder}dupe/'
46   Вызывает self.assertTrue(AssetTools.duplicate(folder_name, dupe_name))
47   Записывает в folders значение AssetTools.list_folders(dupe_name)
48   Вызывает self.assertEqual(list(folders), [f'{dupe_name}sub/'])
49   Вызывает self.assertTrue(AssetTools.exists(f'{dupe_name}sub/test'))
```

<a id="sym-2109578"></a>

## test_duplicate_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 51 · function

```
test_duplicate_asset(self)
```

AST · строки 51–56

```
52 Операция — """Ensures that we can duplicate assets"""
53 В контексте — with create_temp_folder() as test_folder
54   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
55   Вызывает self.assertTrue(AssetTools.duplicate(f'{test_folder}test', f'{test_folder}dupe'))
56   Вызывает self.assertTrue(AssetTools.exists(f'{test_folder}dupe'))
```

<a id="sym-2109579"></a>

## test_move_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 58 · function

```
test_move_folder(self)
```

AST · строки 58–67

```
59 Операция — """Ensures that we can move folders"""
60 В контексте — with create_temp_folder() as test_folder
61   Записывает в folder_name значение f'{test_folder}test/'
62   Вызывает AssetTools.create_folder(folder_name)
63   Записывает в new_name значение f'{test_folder}new_test/'
64   Вызывает self.assertTrue(AssetTools.move(folder_name, new_name))
66   Записывает в folders значение AssetTools.list_folders(test_folder)
67   Вызывает self.assertEqual(list(folders), [new_name])
```

<a id="sym-2109580"></a>

## test_move_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 69 · function

```
test_move_asset(self)
```

AST · строки 69–75

```
70 Операция — """Ensures that we can move assets"""
71 В контексте — with create_temp_folder() as test_folder
72   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
73   Записывает в new_name значение f'{test_folder}new_test'
74   Вызывает self.assertTrue(AssetTools.move(f'{test_folder}test', new_name))
75   Вызывает self.assertTrue(AssetTools.exists(new_name))
```

<a id="sym-2109581"></a>

## test_delete_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 77 · function

```
test_delete_folder(self)
```

AST · строки 77–86

```
78 Операция — """Ensures we can create and delete a folder"""
79 В контексте — with create_temp_folder() as test_folder
80   Записывает в folder_name значение f'{test_folder}test/'
81   Вызывает self.assertTrue(AssetTools.create_folder(folder_name))
82   Вызывает self.assertTrue(AssetTools.exists(folder_name))
83   Вызывает self.assertTrue(AssetTools.delete(folder_name))
84   Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
85   Операция — assert eas
86   Вызывает self.assertFalse(eas.does_directory_exist(folder_name))
```

<a id="sym-2109582"></a>

## test_delete_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 88 · function

```
test_delete_asset(self)
```

AST · строки 88–95

```
89 Операция — """Ensures that we can delete assets"""
90 В контексте — with create_temp_folder() as test_folder
91   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
92   Записывает в asset_path значение f'{test_folder}test'
93   Вызывает self.assertTrue(AssetTools.exists(asset_path))
94   Вызывает self.assertTrue(AssetTools.delete(asset_path))
95   Вызывает self.assertFalse(AssetTools.exists(asset_path))
```

<a id="sym-2109583"></a>

## test_load_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 97 · function

```
test_load_asset(self)
```

AST · строки 97–103

```
98 Операция — """Ensures that we can load assets"""
99 В контексте — with create_temp_folder() as test_folder
100   Записывает в asset значение DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
101   Записывает в asset_path значение f'{test_folder}test'
102   Записывает в loaded_asset значение AssetTools.load_asset(asset_path)
103   Вызывает self.assertEqual(asset, loaded_asset)
```

<a id="sym-2109584"></a>

## test_save_assets

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 105 · function

```
test_save_assets(self)
```

AST · строки 105–118

```
106 Операция — """Ensures that we can save an asset"""
107 В контексте — with create_temp_folder() as test_folder
108   Записывает в asset значение DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
109   Записывает в asset_path значение f'{test_folder}test'
110   Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
111   Операция — assert eas
112   Вызывает eas.set_dirty_flag(asset, True)
113   Вызывает self.assertTrue(AssetTools.save_assets([asset_path]))
114   Вызывает self.assertFalse(AssetTools.is_dirty(asset_path))
115   Записывает в automation_dir значение unreal.Paths.convert_relative_path_to_full( unreal.Paths.automation_transient_dir())
117   Записывает в relative_path значение asset_path.removeprefix(AUTOMATION_MOUNT_POINT)
118   Вызывает self.assertTrue(os.path.exists(os.path.join(automation_dir, f'{relative_path}.uasset')))
```

<a id="sym-2109585"></a>

## test_save_assets_empty_saves_all_dirty

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 120 · function

```
test_save_assets_empty_saves_all_dirty(self)
```

AST · строки 120–130

```
121 Операция — """Ensures that passing an empty list saves all dirty assets"""
122 В контексте — with create_temp_folder() as test_folder
123   Записывает в asset значение DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
124   Записывает в asset_path значение f'{test_folder}test'
125   Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
126   Операция — assert eas
127   Вызывает eas.set_dirty_flag(asset, True)
128   Вызывает self.assertTrue(AssetTools.is_dirty(asset_path))
129   Вызывает self.assertTrue(AssetTools.save_assets([]))
130   Вызывает self.assertFalse(AssetTools.is_dirty(asset_path))
```

<a id="sym-2109586"></a>

## test_is_dirty

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 132 · function

```
test_is_dirty(self)
```

AST · строки 132–144

```
133 Операция — """Ensures that we can check if an asset has unsaved changes"""
134 В контексте — with create_temp_folder() as test_folder
135   Записывает в asset значение DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
136   Записывает в asset_path значение f'{test_folder}test'
137   Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
138   Операция — assert eas
139   Вызывает AssetTools.save_assets([asset_path])
140   Вызывает self.assertFalse(AssetTools.is_dirty(asset_path))
141   Вызывает eas.set_dirty_flag(asset, True)
142   Вызывает self.assertTrue(AssetTools.is_dirty(asset_path))
143   Вызывает AssetTools.save_assets([asset_path])
144   Вызывает self.assertFalse(AssetTools.is_dirty(asset_path))
```

<a id="sym-2109587"></a>

## test_is_dirty_never_saved

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 146 · function

```
test_is_dirty_never_saved(self)
```

AST · строки 146–160

```
147 Операция — """Ensures that is_dirty returns True for an asset that exists only in memory."""
148 В контексте — with create_temp_folder() as test_folder
149   Вызывает DataAssetTools.create(test_folder, 'original', unreal.InputAction.static_class())
150   Записывает в original_path значение f'{test_folder}original'
151   Вызывает AssetTools.save_assets([original_path])
153   Записывает в dupe_path значение f'{test_folder}dupe'
154   Вызывает self.assertTrue(AssetTools.duplicate(original_path, dupe_path))
156   Вызывает self.assertFalse(AssetTools.is_dirty(original_path))
157   Вызывает self.assertTrue(AssetTools.is_dirty(dupe_path))
159   Вызывает AssetTools.save_assets([dupe_path])
160   Вызывает self.assertFalse(AssetTools.is_dirty(dupe_path))
```

<a id="sym-2109588"></a>

## test_find_assets_empty_folder_searches_whole_project

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 162 · function

```
test_find_assets_empty_folder_searches_whole_project(self)
```

AST · строки 162–172

```
163 Операция — """Ensures find_assets('') returns the union of /Game/ and all plugin
    content folders, including engine plugins."""
165 В контексте — with create_temp_folder() as test_folder
166   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
167   Записывает в asset_path значение f'{test_folder}test'
168   Записывает в expected значение set(AssetTools.find_assets('/Game/'))
169   Цикл — for plugin_path in AssetTools.get_plugin_content_paths(include_engine=True)
170     Вызывает expected.update(AssetTools.find_assets(plugin_path))
171   Записывает в results значение set(AssetTools.find_assets(''))
172   Вызывает self.assertEqual(results, expected)
```

<a id="sym-2109589"></a>

## test_get_plugin_content_paths_include_engine_is_strict_superset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 174 · function

```
test_get_plugin_content_paths_include_engine_is_strict_superset(self)
```

AST · строки 174–182

```
175 Операция — """include_engine=True must add engine plugin paths on top of the
    default project-plugin set."""
177 Записывает в project значение set(AssetTools.get_plugin_content_paths())
178 Записывает в all_plugins значение set(AssetTools.get_plugin_content_paths(include_engine=True))
179 Вызывает self.assertTrue(project.issubset(all_plugins))
180 Вызывает self.assertGreater(len(all_plugins), len(project), f'expected engine plugins to add at least one path; ' f'project={project}, all={all_plugins}')
```

<a id="sym-2109590"></a>

## test_find_assets_native_type_filter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 184 · function

```
test_find_assets_native_type_filter(self)
```

AST · строки 184–190

```
185 Операция — """Ensures find_assets returns native (non-Blueprint) assets when asset_type is set."""
186 В контексте — with create_temp_folder() as test_folder
187   Вызывает DataAssetTools.create(test_folder, 'MyAction', unreal.InputAction.static_class())
188   Записывает в asset_path значение f'{test_folder}MyAction'
189   Записывает в results значение AssetTools.find_assets(test_folder, asset_type=unreal.InputAction.static_class())
190   Вызывает self.assertIn(asset_path, results)
```

<a id="sym-2109591"></a>

## test_find_assets_name_filter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 192 · function

```
test_find_assets_name_filter(self)
```

AST · строки 192–199

```
193 Операция — """Ensures find_assets filters by case-insensitive name substring when name is set."""
194 В контексте — with create_temp_folder() as test_folder
195   Вызывает DataAssetTools.create(test_folder, 'MyAction', unreal.InputAction.static_class())
196   Вызывает DataAssetTools.create(test_folder, 'OtherAsset', unreal.InputAction.static_class())
197   Записывает в results значение AssetTools.find_assets(test_folder, name='action')
198   Вызывает self.assertIn(f'{test_folder}MyAction', results)
199   Вызывает self.assertNotIn(f'{test_folder}OtherAsset', results)
```

<a id="sym-2109592"></a>

## test_find_assets_returns_package_paths

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 201 · function

```
test_find_assets_returns_package_paths(self)
```

AST · строки 201–206

```
202 Операция — """Ensures find_assets returns clean package paths without a .ObjectName suffix."""
203 В контексте — with create_temp_folder() as test_folder
204   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
205   Записывает в results значение AssetTools.find_assets(test_folder)
206   Вызывает self.assertEqual(results, [f'{test_folder}test'])
```

<a id="sym-2109593"></a>

## test_to_package_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 208 · function

```
test_to_package_path(self)
```

AST · строки 208–218

```
209 Операция — """_to_package_path normalizes full object paths to package paths."""
210 Записывает в cases значение [ ('/Game/Foo/Bar.Bar', '/Game/Foo/Bar'), ('/Game/Foo/Bar', '/Game/Foo/Bar'), ('/Script/Engine.InputAction', '/Script/Engine'), ]
215 Цикл — for input_path, expected in cases
216   В контексте — with self.subTest(input_path=input_path)
217     Вызывает self.assertEqual( AssetTools._to_package_path(input_path), expected)
```

<a id="sym-2109594"></a>

## test_can_edit_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 220 · function

```
test_can_edit_asset(self)
```

AST · строки 220–226

```
221 Операция — """A locally created asset should be editable."""
222 В контексте — with create_temp_folder() as test_folder
223   Вызывает DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
225   Записывает в asset_path значение f'{test_folder}test'
226   Вызывает self.assertTrue(AssetTools.can_edit_asset(asset_path))
```

<a id="sym-2109595"></a>

## test_can_edit_asset_accepts_full_object_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 228 · function

```
test_can_edit_asset_accepts_full_object_path(self)
```

AST · строки 228–234

```
229 Операция — """can_edit_asset normalizes full object paths via _to_package_path."""
230 В контексте — with create_temp_folder() as test_folder
231   Вызывает DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
233   Записывает в full_object_path значение f'{test_folder}test.test'
234   Вызывает self.assertTrue(AssetTools.can_edit_asset(full_object_path))
```

<a id="sym-2109596"></a>

## test_can_edit_asset_nonexistent_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 236 · function

```
test_can_edit_asset_nonexistent_raises(self)
```

AST · строки 236–240

```
237 Операция — """can_edit_asset raises for a non-existent asset."""
238 В контексте — with toolset_registry.tool_raising_exceptions()
239   В контексте — with self.assertRaises(RuntimeError)
240     Вызывает AssetTools.can_edit_asset('/Game/DoesNotExist/Fake')
```

<a id="sym-2109597"></a>

## test_is_checked_out_false_for_new_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 242 · function

```
test_is_checked_out_false_for_new_asset(self)
```

AST · строки 242–248

```
243 Операция — """A locally created asset should not be checked out when source control is not enabled."""
244 В контексте — with create_temp_folder() as test_folder
245   Вызывает DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
247   Записывает в asset_path значение f'{test_folder}test'
248   Вызывает self.assertFalse(AssetTools.is_checked_out(asset_path))
```

<a id="sym-2109598"></a>

## test_is_checked_out_true_when_checked_out_by_me

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 250 · function

```
test_is_checked_out_true_when_checked_out_by_me(self)
```

AST · строки 250–259

```
251 Операция — """is_checked_out returns True when the asset is checked out by the current user."""
252 Записывает в mock_state значение mock.MagicMock()
253 Записывает в mock_state.is_checked_out значение True
254 В контексте — with create_temp_folder() as test_folder
255   Вызывает DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
257   Записывает в asset_path значение f'{test_folder}test'
258   В контексте — with mock.patch.object(AssetTools, '_sc_state', return_value=mock_state)
259     Вызывает self.assertTrue(AssetTools.is_checked_out(asset_path))
```

<a id="sym-2109599"></a>

## test_can_edit_asset_false_when_checked_out_by_other

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 261 · function

```
test_can_edit_asset_false_when_checked_out_by_other(self)
```

AST · строки 261–270

```
262 Операция — """can_edit_asset returns False when the asset is checked out by another user."""
263 Записывает в mock_state значение mock.MagicMock()
264 Записывает в mock_state.is_checked_out_other значение True
265 В контексте — with create_temp_folder() as test_folder
266   Вызывает DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
268   Записывает в asset_path значение f'{test_folder}test'
269   В контексте — with mock.patch.object(AssetTools, '_sc_state', return_value=mock_state)
270     Вызывает self.assertFalse(AssetTools.can_edit_asset(asset_path))
```

<a id="sym-2109600"></a>

## test_is_checked_out_nonexistent_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 272 · function

```
test_is_checked_out_nonexistent_raises(self)
```

AST · строки 272–276

```
273 Операция — """is_checked_out raises for a non-existent asset."""
274 В контексте — with toolset_registry.tool_raising_exceptions()
275   В контексте — with self.assertRaises(RuntimeError)
276     Вызывает AssetTools.is_checked_out('/Game/DoesNotExist/Fake')
```

<a id="sym-2109601"></a>

## test_get_referencers_empty_for_new_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 278 · function

```
test_get_referencers_empty_for_new_asset(self)
```

AST · строки 278–285

```
279 Операция — """A freshly created asset (full object path) should have no referencers."""
280 В контексте — with create_temp_folder() as test_folder
281   Вызывает DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
283   Записывает в full_object_path значение f'{test_folder}test.test'
284   Записывает в referencers значение AssetTools.get_referencers(full_object_path)
285   Вызывает self.assertEqual(len(referencers), 0)
```

<a id="sym-2109602"></a>

## test_get_dependencies_empty_for_new_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 287 · function

```
test_get_dependencies_empty_for_new_asset(self)
```

AST · строки 287–294

```
288 Операция — """A freshly created unsaved asset (full object path) should have no dependencies."""
289 В контексте — with create_temp_folder() as test_folder
290   Вызывает DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
292   Записывает в full_object_path значение f'{test_folder}test.test'
293   Записывает в dependencies значение AssetTools.get_dependencies(full_object_path)
294   Вызывает self.assertEqual(len(dependencies), 0)
```

<a id="sym-2109603"></a>

## test_get_referencers_nonexistent_asset_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 296 · function

```
test_get_referencers_nonexistent_asset_raises(self)
```

AST · строки 296–300

```
297 Операция — """get_referencers raises for a non-existent asset."""
298 В контексте — with toolset_registry.tool_raising_exceptions()
299   В контексте — with self.assertRaises(RuntimeError)
300     Вызывает AssetTools.get_referencers('/Game/DoesNotExist/Fake')
```

<a id="sym-2109604"></a>

## test_get_dependencies_nonexistent_asset_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 302 · function

```
test_get_dependencies_nonexistent_asset_raises(self)
```

AST · строки 302–306

```
303 Операция — """get_dependencies raises for a non-existent asset."""
304 В контексте — with toolset_registry.tool_raising_exceptions()
305   В контексте — with self.assertRaises(RuntimeError)
306     Вызывает AssetTools.get_dependencies('/Game/DoesNotExist/Fake')
```

<a id="sym-2109605"></a>

## test_find_assets_tag_filter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 308 · function

```
test_find_assets_tag_filter(self)
```

AST · строки 308–331

```
309 Операция — """find_assets tags includes DataTable (has RowStruct) and excludes plain DataAssets."""
310 В контексте — with create_temp_folder() as test_folder
311   Записывает в factory значение unreal.DataTableFactory()
312   Вызывает factory.set_editor_property('struct', unreal.TableRowBase.static_struct())
313   Записывает в dt значение unreal.AssetToolsHelpers.get_asset_tools().create_asset( 'TestTable', test_folder, unreal.DataTable, factory)
315   Операция — assert dt
316   Вызывает DataAssetTools.create(test_folder, 'TestAction', unreal.InputAction.static_class())
317   Записывает в dt_path значение f'{test_folder}TestTable'
318   Записывает в action_path значение f'{test_folder}TestAction'
319   Вызывает AssetTools.save_assets([dt_path, action_path])
320   Записывает в ar значение unreal.AssetRegistryHelpers.get_asset_registry()
321   Вызывает ar.scan_paths_synchronous([test_folder], True)
322   Записывает в dt_tags значение AssetTools.get_asset_tags(dt_path)
323   Записывает в action_tags значение AssetTools.get_asset_tags(action_path)
324   Записывает в exclusive_tag значение next(k for k in dt_tags if k not in action_tags)
325   Записывает в tag_value значение dt_tags[exclusive_tag]
326   Вызывает self.assertIn(dt_path, AssetTools.find_assets( test_folder, tags={exclusive_tag: tag_value}))
328   Вызывает self.assertNotIn(action_path, AssetTools.find_assets( test_folder, tags={exclusive_tag: tag_value}))
330   Вызывает self.assertNotIn(dt_path, AssetTools.find_assets( test_folder, tags={exclusive_tag: tag_value + '_wrong'}))
```

<a id="sym-2109606"></a>

## test_get_asset_tags

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 333 · function

```
test_get_asset_tags(self)
```

AST · строки 333–346

```
334 Операция — """get_asset_tags returns RowStruct registry tag for a DataTable without loading it."""
335 В контексте — with create_temp_folder() as test_folder
336   Записывает в factory значение unreal.DataTableFactory()
337   Вызывает factory.set_editor_property('struct', unreal.TableRowBase.static_struct())
338   Записывает в dt значение unreal.AssetToolsHelpers.get_asset_tools().create_asset( 'TestTable', test_folder, unreal.DataTable, factory)
340   Операция — assert dt
341   Записывает в dt_path значение f'{test_folder}TestTable'
342   Вызывает AssetTools.save_assets([dt_path])
343   Вызывает unreal.AssetRegistryHelpers.get_asset_registry().scan_paths_synchronous( [test_folder], True)
345   Записывает в tags значение AssetTools.get_asset_tags(dt_path)
346   Вызывает self.assertIn('RowStructure', tags)
```

<a id="sym-2109607"></a>

## test_get_asset_tags_nonexistent_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 348 · function

```
test_get_asset_tags_nonexistent_raises(self)
```

AST · строки 348–352

```
349 Операция — """get_asset_tags raises for a non-existent asset."""
350 В контексте — with toolset_registry.tool_raising_exceptions()
351   В контексте — with self.assertRaises(RuntimeError)
352     Вызывает AssetTools.get_asset_tags('/Game/DoesNotExist/Fake')
```

<a id="sym-2109608"></a>

## test_get_asset_class_native_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 354 · function

```
test_get_asset_class_native_asset(self)
```

AST · строки 354–359

```
355 Операция — """get_asset_class returns the native class name for non-Blueprint assets."""
356 В контексте — with create_temp_folder() as test_folder
357   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
358   Записывает в asset_path значение f'{test_folder}test'
359   Вызывает self.assertEqual(AssetTools.get_asset_class(asset_path), 'InputAction')
```

<a id="sym-2109609"></a>

## test_get_asset_class_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 361 · function

```
test_get_asset_class_blueprint(self)
```

AST · строки 361–373

```
362 Операция — """get_asset_class returns the generated class name (asset_name + '_C') for Blueprint assets."""
363 В контексте — with create_temp_folder() as test_folder
364   Записывает в factory значение unreal.BlueprintFactory()
365   Вызывает factory.set_editor_property('parent_class', unreal.Actor.static_class())
366   Записывает в bp значение unreal.AssetToolsHelpers.get_asset_tools().create_asset( 'TestBP', test_folder, unreal.Blueprint, factory)
368   Операция — assert bp
369   Записывает в bp_path значение f'{test_folder}TestBP'
370   Вызывает AssetTools.save_assets([bp_path])
371   Вызывает unreal.AssetRegistryHelpers.get_asset_registry().scan_paths_synchronous( [test_folder], True)
373   Вызывает self.assertEqual(AssetTools.get_asset_class(bp_path), 'TestBP_C')
```

<a id="sym-2109610"></a>

## test_get_asset_class_nonexistent_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 375 · function

```
test_get_asset_class_nonexistent_raises(self)
```

AST · строки 375–379

```
376 Операция — """get_asset_class raises for a non-existent asset."""
377 В контексте — with toolset_registry.tool_raising_exceptions()
378   В контексте — with self.assertRaises(RuntimeError)
379     Вызывает AssetTools.get_asset_class('/Game/DoesNotExist/Fake')
```

<a id="sym-2109611"></a>

## test_update_metadata_tags_set_and_get

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 381 · function

```
test_update_metadata_tags_set_and_get(self)
```

AST · строки 381–389

```
382 Операция — """update_metadata_tags sets tags that get_metadata_tags returns."""
383 В контексте — with create_temp_folder() as test_folder
384   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
385   Записывает в asset_path значение f'{test_folder}test'
386   Вызывает AssetTools.update_metadata_tags(asset_path, set_tags={'TagA': 'value_a', 'TagB': 'value_b'})
387   Записывает в tags значение AssetTools.get_metadata_tags(asset_path)
388   Вызывает self.assertEqual(tags['TagA'], 'value_a')
389   Вызывает self.assertEqual(tags['TagB'], 'value_b')
```

<a id="sym-2109612"></a>

## test_update_metadata_tags_remove

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 391 · function

```
test_update_metadata_tags_remove(self)
```

AST · строки 391–400

```
392 Операция — """update_metadata_tags removes specified tags; removing a missing tag is a no-op."""
393 В контексте — with create_temp_folder() as test_folder
394   Вызывает DataAssetTools.create(test_folder, 'test', unreal.InputAction.static_class())
395   Записывает в asset_path значение f'{test_folder}test'
396   Вызывает AssetTools.update_metadata_tags(asset_path, set_tags={'TagA': 'value_a', 'TagB': 'value_b'})
397   Вызывает AssetTools.update_metadata_tags(asset_path, remove_tags=['TagA', 'TagC'])
398   Записывает в tags значение AssetTools.get_metadata_tags(asset_path)
399   Вызывает self.assertNotIn('TagA', tags)
400   Вызывает self.assertIn('TagB', tags)
```

<a id="sym-2109613"></a>

## test_get_metadata_tags_nonexistent_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 402 · function

```
test_get_metadata_tags_nonexistent_raises(self)
```

AST · строки 402–406

```
403 Операция — """get_metadata_tags raises for a non-existent asset."""
404 В контексте — with toolset_registry.tool_raising_exceptions()
405   В контексте — with self.assertRaises(RuntimeError)
406     Вызывает AssetTools.get_metadata_tags('/Game/DoesNotExist/Fake')
```

<a id="sym-2109614"></a>

## test_update_metadata_tags_nonexistent_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 408 · function

```
test_update_metadata_tags_nonexistent_raises(self)
```

AST · строки 408–412

```
409 Операция — """update_metadata_tags raises for a non-existent asset."""
410 В контексте — with toolset_registry.tool_raising_exceptions()
411   В контексте — with self.assertRaises(RuntimeError)
412     Вызывает AssetTools.update_metadata_tags('/Game/DoesNotExist/Fake', set_tags={'MyTag': 'value'})
```

<a id="sym-2109615"></a>

## test_referencers_and_dependencies_are_consistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 414 · function

```
test_referencers_and_dependencies_are_consistent(self)
```

AST · строки 414–442

```
415 Операция — """Verify both directions of an InputMappingContext -> InputAction relationship."""
416 В контексте — with create_temp_folder() as test_folder
417   Записывает в action значение DataAssetTools.create( test_folder, 'TestAction', unreal.InputAction.static_class())
419   Записывает в ctx значение DataAssetTools.create( test_folder, 'TestCtx', unreal.InputMappingContext.static_class())
422   Записывает в mapping значение unreal.EnhancedActionKeyMapping()
423   Вызывает mapping.set_editor_property('action', action)
424   Записывает в mapping_data значение unreal.InputMappingContextMappingData()
425   Вызывает mapping_data.set_editor_property('mappings', [mapping])
426   Вызывает ctx.set_editor_property('default_key_mappings', mapping_data)
428   Записывает в action_path значение f'{test_folder}TestAction'
429   Записывает в ctx_path значение f'{test_folder}TestCtx'
430   Вызывает AssetTools.save_assets([action_path, ctx_path])
431   Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
432   Вызывает registry.scan_paths_synchronous([test_folder], True)
434   Записывает в referencers значение AssetTools.get_referencers(action_path)
435   Вызывает self.assertIn( ctx_path, referencers, f'{ctx_path} not in referencers: {referencers}')
439   Записывает в dependencies значение AssetTools.get_dependencies(ctx_path)
440   Вызывает self.assertIn( action_path, dependencies, f'{action_path} not in dependencies: {dependencies}')
```

<a id="sym-2109616"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 448 · function

```
setUp(self)
```

AST · строки 448–454

```
449 Записывает в self._exit_stack значение ExitStack()
450 Вызывает self.addCleanup(self._exit_stack.close)
451 Записывает в project_saved_dir значение unreal.Paths.convert_relative_path_to_full( unreal.Paths.project_saved_dir())
453 Записывает в self._tmpdir значение self._exit_stack.enter_context( tempfile.TemporaryDirectory(dir=project_saved_dir))
```

<a id="sym-2109617"></a>

## test_read_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 456 · function

```
test_read_file(self)
```

AST · строки 456–461

```
457 Операция — """Ensures we can read text content from a file within the project directory."""
458 Записывает в path значение os.path.join(self._tmpdir, 'hello.txt')
459 В контексте — with open(path, 'w', encoding='utf-8') as f
460   Вызывает f.write('hello world')
461 Вызывает self.assertEqual(AssetTools.read_file(path), 'hello world')
```

<a id="sym-2109618"></a>

## test_read_file_not_found

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 463 · function

```
test_read_file_not_found(self)
```

AST · строки 463–467

```
464 Операция — """Ensures read_file raises when the file does not exist."""
465 В контексте — with toolset_registry.tool_raising_exceptions()
466   В контексте — with self.assertRaisesRegex(RuntimeError, 'FileNotFoundError')
467     Вызывает AssetTools.read_file(os.path.join(self._tmpdir, 'missing.txt'))
```

<a id="sym-2109619"></a>

## test_read_file_outside_project

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 469 · function

```
test_read_file_outside_project(self)
```

AST · строки 469–474

```
470 Операция — """Ensures read_file raises for paths outside the project directory."""
471 Записывает в outside_path значение os.path.join(tempfile.gettempdir(), 'outside.txt')
472 В контексте — with toolset_registry.tool_raising_exceptions()
473   В контексте — with self.assertRaisesRegex(RuntimeError, 'ValueError')
474     Вызывает AssetTools.read_file(outside_path)
```

<a id="sym-2109620"></a>

## test_write_file_txt

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 476 · function

```
test_write_file_txt(self)
```

AST · строки 476–481

```
477 Операция — """Ensures we can write a plain text file within the project directory."""
478 Записывает в path значение os.path.join(self._tmpdir, 'out.txt')
479 Вызывает AssetTools.write_file(path, 'some text')
480 В контексте — with open(path, encoding='utf-8') as f
481   Вызывает self.assertEqual(f.read(), 'some text')
```

<a id="sym-2109621"></a>

## test_write_file_json

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 483 · function

```
test_write_file_json(self)
```

AST · строки 483–489

```
484 Операция — """Ensures we can write a JSON file."""
485 Записывает в path значение os.path.join(self._tmpdir, 'data.json')
486 Записывает в content значение '{"key": "value"}'
487 Вызывает AssetTools.write_file(path, content)
488 В контексте — with open(path, encoding='utf-8') as f
489   Вызывает self.assertEqual(f.read(), content)
```

<a id="sym-2109622"></a>

## test_write_file_csv

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 491 · function

```
test_write_file_csv(self)
```

AST · строки 491–497

```
492 Операция — """Ensures we can write a CSV file."""
493 Записывает в path значение os.path.join(self._tmpdir, 'data.csv')
494 Записывает в content значение 'a,b,c\n1,2,3\n'
495 Вызывает AssetTools.write_file(path, content)
496 В контексте — with open(path, encoding='utf-8') as f
497   Вызывает self.assertEqual(f.read(), content)
```

<a id="sym-2109623"></a>

## test_write_file_html

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 499 · function

```
test_write_file_html(self)
```

AST · строки 499–505

```
500 Операция — """Ensures we can write an HTML file."""
501 Записывает в path значение os.path.join(self._tmpdir, 'page.html')
502 Записывает в content значение '<html><body>hello</body></html>'
503 Вызывает AssetTools.write_file(path, content)
504 В контексте — with open(path, encoding='utf-8') as f
505   Вызывает self.assertEqual(f.read(), content)
```

<a id="sym-2109624"></a>

## test_write_file_py

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 507 · function

```
test_write_file_py(self)
```

AST · строки 507–513

```
508 Операция — """Ensures we can write a Python file."""
509 Записывает в path значение os.path.join(self._tmpdir, 'script.py')
510 Записывает в content значение 'print("hello")\n'
511 Вызывает AssetTools.write_file(path, content)
512 В контексте — with open(path, encoding='utf-8') as f
513   Вызывает self.assertEqual(f.read(), content)
```

<a id="sym-2109625"></a>

## test_write_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 515 · function

```
test_write_file_unsupported_extension(self)
```

AST · строки 515–519

```
516 Операция — """Ensures write_file raises for disallowed extensions."""
517 В контексте — with toolset_registry.tool_raising_exceptions()
518   В контексте — with self.assertRaisesRegex(RuntimeError, 'ValueError')
519     Вызывает AssetTools.write_file(os.path.join(self._tmpdir, 'binary.exe'), 'data')
```

<a id="sym-2109626"></a>

## test_write_file_creates_directories

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 521 · function

```
test_write_file_creates_directories(self)
```

AST · строки 521–525

```
522 Операция — """Ensures write_file creates intermediate directories as needed."""
523 Записывает в path значение os.path.join(self._tmpdir, 'subdir', 'nested', 'out.txt')
524 Вызывает AssetTools.write_file(path, 'text')
525 Вызывает self.assertTrue(os.path.exists(path))
```

<a id="sym-2109627"></a>

## test_write_file_outside_project

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 527 · function

```
test_write_file_outside_project(self)
```

AST · строки 527–532

```
528 Операция — """Ensures write_file raises for paths outside the project directory."""
529 Записывает в outside_path значение os.path.join(tempfile.gettempdir(), 'outside.txt')
530 В контексте — with toolset_registry.tool_raising_exceptions()
531   В контексте — with self.assertRaisesRegex(RuntimeError, 'ValueError')
532     Вызывает AssetTools.write_file(outside_path, 'data')
```

<a id="sym-2109628"></a>

## test_read_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 534 · function

```
test_read_file_unsupported_extension(self)
```

AST · строки 534–541

```
535 Операция — """Ensures read_file raises for disallowed extensions."""
536 Записывает в path значение os.path.join(self._tmpdir, 'binary.exe')
537 В контексте — with open(path, 'w', encoding='utf-8') as f
538   Вызывает f.write('data')
539 В контексте — with toolset_registry.tool_raising_exceptions()
540   В контексте — with self.assertRaisesRegex(RuntimeError, 'ValueError')
541     Вызывает AssetTools.read_file(path)
```

<a id="sym-2109629"></a>

## test_write_file_read_only_checkout_fails

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 543 · function

```
test_write_file_read_only_checkout_fails(self)
```

AST · строки 543–553

```
544 Операция — """Ensures write_file raises when file is read-only and checkout fails."""
545 Записывает в path значение os.path.join(self._tmpdir, 'locked.txt')
546 В контексте — with open(path, 'w', encoding='utf-8') as f
547   Вызывает f.write('original')
548 Вызывает os.chmod(path, 0o444)
549 Вызывает self.addCleanup(os.chmod, path, 0o644)
550 В контексте — with (mock.patch.object(AssetTools, '_check_out_file', return_value=False), toolset_registry.tool_raising_exceptions(), self.assertRaisesRegex(RuntimeError, 'could not be checked out'))
553   Вызывает AssetTools.write_file(path, 'new content')
```

<a id="sym-2109630"></a>

## test_read_file_too_large

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 555 · function

```
test_read_file_too_large(self)
```

AST · строки 555–563

```
556 Операция — """Ensures read_file raises when the file exceeds _MAX_READ_FILE_BYTES."""
557 Записывает в path значение os.path.join(self._tmpdir, 'large.txt')
558 В контексте — with open(path, 'w', encoding='utf-8') as f
559   Вызывает f.write('x' * 20)
560 В контексте — with toolset_registry.tool_raising_exceptions()
561   В контексте — with mock.patch.object(AssetTools, '_MAX_READ_FILE_BYTES', 10)
562     В контексте — with self.assertRaisesRegex(RuntimeError, 'ValueError')
563       Вызывает AssetTools.read_file(path)
```

<a id="sym-2109631"></a>

## test_round_trip_file_in_project_content

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 565 · function

```
test_round_trip_file_in_project_content(self)
```

AST · строки 565–571

```
566 Операция — """Confirms write then read works under the project Content/ directory (/Game/)."""
567 Записывает в parent значение unreal.Paths.convert_relative_path_to_full(unreal.Paths.project_content_dir())
568 Записывает в tmpdir значение self._exit_stack.enter_context(tempfile.TemporaryDirectory(dir=parent))
569 Записывает в path значение os.path.join(tmpdir, 'roundtrip.txt')
570 Вызывает AssetTools.write_file(path, 'game content')
571 Вызывает self.assertEqual(AssetTools.read_file(path), 'game content')
```

<a id="sym-2109632"></a>

## test_round_trip_file_in_engine_plugin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 573 · function

```
test_round_trip_file_in_engine_plugin(self)
```

AST · строки 573–591

```
574 Операция — """Confirms write then read works under an engine plugin's Content/ directory."""
575 Записывает в engine_plugins_dir значение os.path.normcase(unreal.Paths.normalize_directory_name( unreal.Paths.convert_relative_path_to_full(unreal.Paths.engine_plugins_dir())))
577 Записывает в engine_plugin_content значение None
578 Цикл — for full_base, _ in AssetTools._iter_content_plugin_base_dirs(include_engine=True)
579   Если not os.path.normcase(full_base).startswith(engine_plugins_dir)
580     Переходит к следующей итерации — continue
581   Записывает в candidate значение os.path.join(full_base, 'Content')
582   Если os.path.isdir(candidate)
583     Записывает в engine_plugin_content значение candidate
584     Выходит из ближайшего цикла или switch — break
585 Если not engine_plugin_content
586   Вызывает self.skipTest('No enabled engine plugin with a Content/ directory was found.')
587 Записывает в tmpdir значение self._exit_stack.enter_context( tempfile.TemporaryDirectory(dir=engine_plugin_content))
589 Записывает в path значение os.path.join(tmpdir, 'roundtrip.txt')
590 Вызывает AssetTools.write_file(path, 'engine plugin content')
591 Вызывает self.assertEqual(AssetTools.read_file(path), 'engine plugin content')
```

<a id="sym-2109633"></a>

## test_round_trip_file_in_saved

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 593 · function

```
test_round_trip_file_in_saved(self)
```

AST · строки 593–597

```
594 Операция — """Confirms write then read works under the project Saved/ directory."""
595 Записывает в path значение os.path.join(self._tmpdir, 'roundtrip.txt')
596 Вызывает AssetTools.write_file(path, 'saved data')
597 Вызывает self.assertEqual(AssetTools.read_file(path), 'saved data')
```

<a id="sym-2109634"></a>

## test_reject_sensitive_paths

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_asset.py, строка 599 · function

```
test_reject_sensitive_paths(self)
```

AST · строки 599–616

```
600 Операция — """Ensures read_file and write_file reject paths in sensitive non-content
    directories (project Source/, Config/, Intermediate/, and the engine tree)."""
602 Записывает в project_dir значение unreal.Paths.convert_relative_path_to_full(unreal.Paths.project_dir())
603 Записывает в engine_dir значение unreal.Paths.convert_relative_path_to_full(unreal.Paths.engine_dir())
604 Записывает в forbidden значение [ os.path.join(project_dir, 'Source', 'leak.txt'), os.path.join(project_dir, 'Config', 'leak.txt'), os.path.join(project_dir, 'Intermediate', 'leak.txt'), os.path.join(engine_dir, 'Source', 'leak.txt'), ]
610 Цикл — for path in forbidden
611   В контексте — with self.subTest(path=path)
612     В контексте — with toolset_registry.tool_raising_exceptions()
613       В контексте — with self.assertRaisesRegex(RuntimeError, 'ValueError')
614         Вызывает AssetTools.read_file(path)
615       В контексте — with self.assertRaisesRegex(RuntimeError, 'ValueError')
616         Вызывает AssetTools.write_file(path, 'data')
```

<a id="sym-2109635"></a>

## assertIn

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 21 · function

```
assertIn(self, item: Any, container: Iterable[Any])
```

AST · строки 21–28

```
22 Операция — """unreal.Array.__repr__ does not display contents so use __str__.

    Args:
        item: Item to search for within the container.
        container: Container to search.
    """
28 Вызывает super().assertIn(item, container, msg=f'{item} not in {container}')
```

<a id="sym-2109636"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 30 · function

```
setUp(self)
```

AST · строки 30–39

```
31 Вызывает super().setUp()
35 Записывает в self._stack значение ExitStack()
36 Записывает в self.test_folder значение self._stack.enter_context(create_temp_folder())
37 Записывает в self.blueprint значение BlueprintTools.create( folder_path=self.test_folder, asset_name='TestBlueprint', asset_type=unreal.Actor.static_class())
```

<a id="sym-2109637"></a>

## tearDown

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 41 · function

```
None tearDown(self)
```

AST · строки 41–45

```
42 Записывает в self.sibling_blueprint значение None
43 Записывает в self.blueprint значение None
44 Вызывает self._stack.close()
45 Вызывает super().tearDown()
```

<a id="sym-2109638"></a>

## test_create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 47 · function

```
test_create(self)
```

AST · строки 47–51

```
48 Операция — """Ensures that we can create a blueprint asset."""
49 Вызывает self.assertIsInstance(self.blueprint, unreal.Blueprint)
50 Вызывает self.assertIsInstance( unreal.get_default_object(self.blueprint.generated_class()), unreal.Actor)
```

<a id="sym-2109639"></a>

## test_create_bad_asset_type_fails

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 54 · function

```
test_create_bad_asset_type_fails(self)
```

AST · строки 54–61

```
55 Операция — """Ensures that creating blueprint asset with invalid type fails."""
56 В контексте — with self.assertToolRaisesRuntimeError(): # Note: The blueprint factory puts up a modal error dialog.
58   Записывает в bad_blueprint значение BlueprintTools.create( folder_path=self.test_folder, asset_name='TestBadBlueprint', asset_type=unreal.StaticMesh.static_class())
61   Вызывает self.assertIsNone(bad_blueprint)
```

<a id="sym-2109640"></a>

## test_create_bad_asset_type_none_fails

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 63 · function

```
test_create_bad_asset_type_none_fails(self)
```

AST · строки 63–69

```
64 Операция — """Ensures that creating blueprint asset with invalid type fails."""
65 В контексте — with self.assertToolRaisesRuntimeError()
66   Записывает в bad_blueprint значение BlueprintTools.create( folder_path=self.test_folder, asset_name='TestBadBlueprint', asset_type=None)
69   Вызывает self.assertIsNone(bad_blueprint)
```

<a id="sym-2109641"></a>

## test_create_dupe_fails

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 71 · function

```
test_create_dupe_fails(self)
```

AST · строки 71–77

```
72 Операция — """Ensures that creating blueprint asset that already exists fails."""
73 В контексте — with self.assertToolRaisesRuntimeError()
74   Записывает в bad_blueprint значение BlueprintTools.create( folder_path=self.test_folder, asset_name='TestBlueprint', asset_type=unreal.Actor.static_class())
77   Вызывает self.assertIsNone(bad_blueprint)
```

<a id="sym-2109642"></a>

## test_get_default_object

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 79 · function

```
test_get_default_object(self)
```

AST · строки 79–83

```
80 Операция — """Ensures get_default_object returns the CDO of the Blueprint's generated class."""
81 Записывает в cdo значение BlueprintTools.get_default_object(self.blueprint)
82 Вызывает self.assertIsInstance(cdo, unreal.Actor)
83 Вызывает self.assertEqual(cdo, unreal.get_default_object(self.blueprint.generated_class()))
```

<a id="sym-2109643"></a>

## test_get_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 85 · function

```
test_get_graph(self)
```

AST · строки 85–90

```
86 Операция — """Ensures that we can get the event graph from a blueprint"""
87 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
88 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor_by_name(self.blueprint, unreal.Name('EventGraph'))
89 Вызывает self.assertIsInstance(graph, unreal.EdGraph)
90 Вызывает self.assertEqual(graph, bp_editor.get_graph())
```

<a id="sym-2109644"></a>

## test_add_get_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 92 · function

```
test_add_get_node(self)
```

AST · строки 92–102

```
93 Операция — """Ensures that we can add and get nodes from the event graph"""
94 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
95 Записывает в added_node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(1, 2))
96 Вызывает self.assertIsNotNone(added_node)
97 Записывает в nodes значение BlueprintTools.find_nodes(graph)
98 Вызывает self.assertIn(added_node, nodes)
99 Записывает в node_info значение BlueprintTools._get_node_info(added_node)
100 Вызывает self.assertEqual(node_info.node, added_node)
101 Вызывает self.assertEqual(node_info.position, unreal.IntPoint(1, 2))
102 Вызывает self.assertEqual(node_info.type_id, 'Development|PrintString')
```

<a id="sym-2109645"></a>

## test_delete_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 104 · function

```
test_delete_node(self)
```

AST · строки 104–109

```
105 Операция — "Ensures that we can remove nodes from Blueprint graphs"
106 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
107 Записывает в added_node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(1, 2))
108 Вызывает BlueprintTools.delete_node(added_node)
109 Вызывает self.assertNotIn(added_node, BlueprintTools.find_nodes(graph))
```

<a id="sym-2109646"></a>

## test_find_node_types_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 111 · function

```
test_find_node_types_name(self)
```

AST · строки 111–120

```
112 Операция — """Ensures that we can find nodes using their name and that results are cached."""
113 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
114 Записывает в graph_key значение graph.get_path_name()
115 Вызывает _BlueprintCache._graph_node_types.pop(graph_key, None)
116 Записывает в node_types значение BlueprintTools.find_node_types(graph, 'Development|PrintString')
117 Вызывает self.assertIn('Development|PrintString', node_types)
118 Вызывает self.assertIn(graph_key, _BlueprintCache._graph_node_types)
119 Записывает в node_types значение BlueprintTools.find_node_types(graph, 'Devel')
120 Вызывает self.assertIn('Development|PrintString', node_types)
```

<a id="sym-2109647"></a>

## test_find_node_types_stale_fingerprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 122 · function

```
test_find_node_types_stale_fingerprint(self)
```

AST · строки 122–145

```
123 Операция — """Ensures that a stale fingerprint on one graph invalidates all sibling graphs too."""
124 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
125 Записывает в graph_key значение graph.get_path_name()
127 Записывает в func_graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
128 Записывает в func_graph_key значение func_graph.get_path_name()
129 Вызывает BlueprintTools.find_node_types(graph, '')
130 Вызывает BlueprintTools.find_node_types(func_graph, '')
131 Записывает в cached_fingerprint значение _BlueprintCache._graph_node_types[graph_key].fingerprint
132 Вызывает self.assertIn(func_graph_key, _BlueprintCache._graph_node_types)
134 Вызывает unreal.BlueprintEditorLibrary.add_member_variable( self.blueprint, 'UIVar', unreal.BlueprintEditorLibrary.get_basic_type_by_name('int'))
137 Вызывает self.assertIn(graph_key, _BlueprintCache._graph_node_types)
138 Вызывает self.assertIn(func_graph_key, _BlueprintCache._graph_node_types)
139 Вызывает self.assertEqual(_BlueprintCache._graph_node_types[graph_key].fingerprint, cached_fingerprint)
142 Вызывает BlueprintTools.find_node_types(graph, '')
143 Записывает в new_fingerprint значение _BlueprintCache._graph_node_types[graph_key].fingerprint
144 Вызывает self.assertNotEqual(new_fingerprint, cached_fingerprint)
145 Вызывает self.assertNotIn(func_graph_key, _BlueprintCache._graph_node_types)
```

<a id="sym-2109648"></a>

## test_find_node_types_macro

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 147 · function

```
test_find_node_types_macro(self)
```

AST · строки 147–153

```
148 Операция — """Ensures that find_node_types includes engine macros in Category|Title format"""
149 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
150 Записывает в node_types значение BlueprintTools.find_node_types(graph, 'Utilities|FlowControl|ForLoop')
151 Вызывает self.assertIn('Utilities|FlowControl|ForLoop', node_types)
152 Записывает в node_types значение BlueprintTools.find_node_types(graph, 'Utilities|FlowControl')
153 Вызывает self.assertIn('Utilities|FlowControl|ForLoop', node_types)
```

<a id="sym-2109649"></a>

## test_find_node_categories_macro

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 155 · function

```
test_find_node_categories_macro(self)
```

AST · строки 155–159

```
156 Операция — """Ensures that find_node_categories includes macro categories"""
157 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
158 Записывает в categories значение BlueprintTools.find_node_categories(graph, 'Utilities|FlowControl')
159 Вызывает self.assertIn('Utilities|FlowControl', categories)
```

<a id="sym-2109650"></a>

## test_create_macro_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 161 · function

```
test_create_macro_node(self)
```

AST · строки 161–167

```
162 Операция — """Ensures that we can create a macro node using its Category|Title type_id"""
163 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
164 Записывает в node значение BlueprintTools.create_node(graph, 'Utilities|FlowControl|ForLoop', unreal.IntPoint(100, 100))
165 Вызывает self.assertIsInstance(node, unreal.EdGraphNode)
166 Вызывает self.assertIn(node, BlueprintTools.find_nodes(graph))
167 Вызывает self.assertEqual(BlueprintTools._get_node_info(node).type_id, 'Utilities|FlowControl|ForLoop')
```

<a id="sym-2109651"></a>

## test_find_node_types_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 169 · function

```
test_find_node_types_pin(self)
```

AST · строки 169–175

```
170 Операция — """Ensures that we can find nodes by using context pins"""
171 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
172 Записывает в added_node значение BlueprintTools.create_node(graph, 'Utilities|String|ToLower', unreal.IntPoint(1, 2))
173 Записывает в node_info значение BlueprintTools._get_node_info(added_node)
174 Записывает в node_types значение BlueprintTools.find_node_types(graph, '', [node_info.output_pins[0].pin_id])
175 Вызывает self.assertIn('Development|PrintString', node_types)
```

<a id="sym-2109652"></a>

## test_find_node_categories_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 177 · function

```
test_find_node_categories_name(self)
```

AST · строки 177–182

```
178 Операция — """Ensures that we can find node categories using their name"""
179 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
180 Записывает в categories значение BlueprintTools.find_node_categories(graph, 'Utilities')
181 Вызывает self.assertGreater(len(categories), 0)
182 Вызывает self.assertIn('Utilities|Operators', categories)
```

<a id="sym-2109653"></a>

## test_find_node_categories_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 184 · function

```
test_find_node_categories_pin(self)
```

AST · строки 184–191

```
185 Операция — """Ensures that we can find node categories by using context pins"""
186 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
187 Записывает в added_node значение BlueprintTools.create_node(graph, 'Utilities|String|ToLower', unreal.IntPoint(1, 2))
188 Записывает в node_info значение BlueprintTools._get_node_info(added_node)
189 Записывает в categories значение BlueprintTools.find_node_categories(graph, '', [node_info.output_pins[0].pin_id])
190 Вызывает self.assertGreater(len(categories), 0)
191 Вызывает self.assertIn('Development', categories)
```

<a id="sym-2109654"></a>

## test_get_set_pin_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 193 · function

```
test_get_set_pin_value(self)
```

AST · строки 193–200

```
194 Операция — """Ensures that we can get and set a pin's value"""
195 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
196 Записывает в added_node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(1, 2))
197 Записывает в node_info значение BlueprintTools._get_node_info(added_node)
198 Записывает в pin значение node_info.input_pins[1].pin_id
199 Вызывает BlueprintTools.set_pin_value(pin, 'Hi there!')
200 Вызывает self.assertEqual(BlueprintTools.get_pin_value(pin), 'Hi there!')
```

<a id="sym-2109655"></a>

## test_set_node_position

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 202 · function

```
test_set_node_position(self)
```

AST · строки 202–208

```
203 Операция — """Ensures that we can set the position of a node"""
204 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
205 Записывает в added_node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(1, 2))
206 Вызывает BlueprintTools.set_node_position(added_node, unreal.IntPoint(100, 200))
207 Записывает в node_info значение BlueprintTools._get_node_info(added_node)
208 Вызывает self.assertEqual(node_info.position, unreal.IntPoint(100, 200))
```

<a id="sym-2109656"></a>

## test_connect_break_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 210 · function

```
test_connect_break_pins(self)
```

AST · строки 210–222

```
211 Операция — """Ensures we can connect two pins and then break two pins' connections"""
212 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
213 Записывает в print_string_node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(200, 200))
214 Записывает в to_lower_node значение BlueprintTools.create_node(graph, 'Utilities|String|ToLower', unreal.IntPoint(100, 200))
215 Записывает в print_string_pin значение BlueprintTools._get_node_info(print_string_node).input_pins[1].pin_id
216 Записывает в to_lower_pin значение BlueprintTools._get_node_info(to_lower_node).output_pins[0].pin_id
217 Вызывает BlueprintTools.connect_pins(to_lower_pin, print_string_pin)
218 Записывает в to_lower_node_info значение BlueprintTools._get_node_info(to_lower_node)
219 Вызывает self.assertGreater(len(to_lower_node_info.output_pins[0].connected_pins), 0)
220 Вызывает BlueprintTools.break_pins(to_lower_pin, print_string_pin)
221 Записывает в to_lower_node_info значение BlueprintTools._get_node_info(to_lower_node)
222 Вызывает self.assertEqual(len(to_lower_node_info.output_pins[0].connected_pins), 0)
```

<a id="sym-2109657"></a>

## test_connect_pins_incompatible_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 224 · function

```
test_connect_pins_incompatible_raises(self)
```

AST · строки 224–235

```
225 Операция — """Ensures that connecting incompatible pins raises."""
226 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
227 Записывает в print_string_node значение BlueprintTools.create_node( graph, 'Development|PrintString', unreal.IntPoint(200, 200))
229 Записывает в to_lower_node значение BlueprintTools.create_node( graph, 'Utilities|String|ToLower', unreal.IntPoint(100, 200))
232 Записывает в exec_out_pin значение BlueprintTools._get_node_info(print_string_node).output_pins[0].pin_id
233 Записывает в string_in_pin значение BlueprintTools._get_node_info(to_lower_node).input_pins[0].pin_id
234 В контексте — with self.assertToolRaisesRuntimeError()
235   Вызывает BlueprintTools.connect_pins(exec_out_pin, string_in_pin)
```

<a id="sym-2109658"></a>

## test_break_pins_not_connected_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 237 · function

```
test_break_pins_not_connected_raises(self)
```

AST · строки 237–247

```
238 Операция — """Ensures that breaking a non-existent connection raises."""
239 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
240 Записывает в print_string_node значение BlueprintTools.create_node( graph, 'Development|PrintString', unreal.IntPoint(200, 200))
242 Записывает в to_lower_node значение BlueprintTools.create_node( graph, 'Utilities|String|ToLower', unreal.IntPoint(100, 200))
244 Записывает в print_string_pin значение BlueprintTools._get_node_info(print_string_node).input_pins[1].pin_id
245 Записывает в to_lower_pin значение BlueprintTools._get_node_info(to_lower_node).output_pins[0].pin_id
246 В контексте — with self.assertToolRaisesRuntimeError()
247   Вызывает BlueprintTools.break_pins(to_lower_pin, print_string_pin)
```

<a id="sym-2109659"></a>

## test_set_pin_value_exec_pin_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 249 · function

```
test_set_pin_value_exec_pin_raises(self)
```

AST · строки 249–256

```
250 Операция — """Ensures that setting a value on an exec pin raises."""
251 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
252 Записывает в print_string_node значение BlueprintTools.create_node( graph, 'Development|PrintString', unreal.IntPoint(1, 2))
254 Записывает в exec_pin значение BlueprintTools._get_node_info(print_string_node).input_pins[0].pin_id
255 В контексте — with self.assertToolRaisesRuntimeError()
256   Вызывает BlueprintTools.set_pin_value(exec_pin, 'invalid')
```

<a id="sym-2109660"></a>

## test_get_node_infos

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 258 · function

```
test_get_node_infos(self)
```

AST · строки 258–265

```
259 Операция — """Ensures get_node_infos returns NodeInfo for each supplied node"""
260 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
261 Записывает в nodes значение BlueprintTools.find_nodes(graph)
262 Записывает в infos значение BlueprintTools.get_node_infos(nodes)
263 Вызывает self.assertEqual(len(infos), len(nodes))
264 Цикл — for node_info in infos
265   Вызывает self.assertIn(node_info.node, nodes)
```

<a id="sym-2109661"></a>

## test_compile_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 267 · function

```
test_compile_blueprint(self)
```

AST · строки 267–277

```
268 Операция — "Ensures that we can compile a Blueprint."
269 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
270 Записывает в print_string_node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(200, 200))
271 Записывает в event_tick_node значение BlueprintTools.find_nodes(graph)[2]
272 Записывает в event_tick_exec_pin значение BlueprintTools._get_node_info(event_tick_node).output_pins[1].pin_id
273 Записывает в print_string_node_pin значение BlueprintTools._get_node_info(print_string_node).input_pins[0].pin_id
274 Вызывает BlueprintTools.connect_pins(event_tick_exec_pin, print_string_node_pin)
275 Вызывает self.assertEqual(self.blueprint.status, unreal.BlueprintStatus.BS_DIRTY)
276 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
277 Вызывает self.assertEqual(self.blueprint.status, unreal.BlueprintStatus.BS_UP_TO_DATE)
```

<a id="sym-2109662"></a>

## test_fail_compile_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 279 · function

```
test_fail_compile_blueprint(self)
```

AST · строки 279–291

```
280 Операция — """Ensures we can receive the compiler errors when compiling a blueprint."""
281 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
282 Записывает в srv_node значение BlueprintTools.create_node(graph, 'Camera|SetRotatorVariable', unreal.IntPoint(200, 200))
283 Записывает в event_tick_node значение BlueprintTools.find_nodes(graph)[2]
284 Записывает в event_tick_exec_pin значение BlueprintTools._get_node_info(event_tick_node).output_pins[1].pin_id
285 Записывает в srv_node_pin значение BlueprintTools._get_node_info(srv_node).input_pins[0].pin_id
286 Вызывает BlueprintTools.connect_pins(event_tick_exec_pin, srv_node_pin)
287 Вызывает unreal.AutomationLibrary.add_expected_plain_log_error( '[Compiler] The current value', 2, False)
289 В контексте — with self.assertToolRaisesRuntimeError() as cm
290   Вызывает BlueprintTools.compile_blueprint(self.blueprint)
291 Вызывает self.assertIn('Compile Errors: ', str(cm.exception))
```

<a id="sym-2109663"></a>

## test_add_member_variable_types

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 293 · function

```
test_add_member_variable_types(self)
```

AST · строки 293–303

```
294 Операция — """Ensures that we can add member variables of various types."""
295 Записывает в cases значение [ ('MyBool', 'bool', bool), ('MyInt', 'int', int), ('MyFloat', 'float', float), ('MyString', 'string', str), ('MyVector', 'Vector', unreal.Vector), ]
302 Цикл — for name, type_name, expected_type in cases
303   Вызывает self.assertIsInstance(self._add_variable_and_get_property(name, type_name), expected_type)
```

<a id="sym-2109664"></a>

## test_add_struct_member_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 305 · function

```
test_add_struct_member_variable(self)
```

AST · строки 305–316

```
306 Операция — """Ensures that we can add a struct member variable of an arbitrary UStruct type."""
307 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
308 Записывает в graph_key значение graph.get_path_name()
309 Вызывает BlueprintTools.find_node_types(graph, '')
310 Вызывает self.assertIn(graph_key, _BlueprintCache._graph_node_types)
311 Вызывает BlueprintTools.add_struct_variable( self.blueprint, 'MyHitResult', unreal.HitResult.static_struct())
313 Вызывает self.assertNotIn(graph_key, _BlueprintCache._graph_node_types)
314 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
315 Записывает в cdo значение unreal.get_default_object(self.blueprint.generated_class())
316 Вызывает self.assertIsInstance(cdo.get_editor_property('MyHitResult'), unreal.HitResult)
```

<a id="sym-2109665"></a>

## test_add_struct_local_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 318 · function

```
test_add_struct_local_variable(self)
```

AST · строки 318–323

```
319 Операция — """Ensures that we can add a struct local variable to a function graph."""
320 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
321 Вызывает BlueprintTools.add_struct_variable( self.blueprint, 'LocalHitResult', unreal.HitResult.static_struct(), graph=graph)
323 Вызывает self.assertIn('LocalHitResult', BlueprintTools.list_variables(self.blueprint, graph=graph))
```

<a id="sym-2109666"></a>

## test_add_struct_function_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 325 · function

```
test_add_struct_function_params(self)
```

AST · строки 325–339

```
326 Операция — """Ensures that we can add struct input and output params to a function graph."""
327 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
328 Записывает в in_pin значение BlueprintTools.add_struct_function_param( graph, 'MyHitInput', unreal.HitResult.static_struct(), True)
330 Вызывает self.assertIsNotNone(in_pin)
331 Записывает в nodes значение BlueprintTools.find_nodes(graph)
332 Записывает в node_info значение BlueprintTools._get_node_info(nodes[0])
333 Вызывает self.assertIn('MyHitInput', [p.name for p in node_info.output_pins])
334 Записывает в out_pin значение BlueprintTools.add_struct_function_param( graph, 'MyHitOutput', unreal.HitResult.static_struct(), False)
336 Вызывает self.assertIsNotNone(out_pin)
337 Записывает в nodes значение BlueprintTools.find_nodes(graph)
338 Записывает в node_info значение BlueprintTools._get_node_info(nodes[1])
339 Вызывает self.assertIn('MyHitOutput', [p.name for p in node_info.input_pins])
```

<a id="sym-2109667"></a>

## test_add_struct_member_variable_duplicate_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 341 · function

```
test_add_struct_member_variable_duplicate_raises(self)
```

AST · строки 341–347

```
342 Операция — """Ensures that adding a struct member variable with a duplicate name raises."""
343 Вызывает BlueprintTools.add_struct_variable( self.blueprint, 'MyHitResult', unreal.HitResult.static_struct())
345 В контексте — with self.assertToolRaisesRuntimeError()
346   Вызывает BlueprintTools.add_struct_variable( self.blueprint, 'MyHitResult', unreal.HitResult.static_struct())
```

<a id="sym-2109668"></a>

## test_add_struct_local_variable_duplicate_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 349 · function

```
test_add_struct_local_variable_duplicate_raises(self)
```

AST · строки 349–356

```
350 Операция — """Ensures that adding a duplicate struct local variable raises."""
351 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
352 Вызывает BlueprintTools.add_struct_variable( self.blueprint, 'LocalHit', unreal.HitResult.static_struct(), graph=graph)
354 В контексте — with self.assertToolRaisesRuntimeError()
355   Вызывает BlueprintTools.add_struct_variable( self.blueprint, 'LocalHit', unreal.HitResult.static_struct(), graph=graph)
```

<a id="sym-2109669"></a>

## test_add_duplicate_struct_function_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 358 · function

```
test_add_duplicate_struct_function_params(self)
```

AST · строки 358–370

```
359 Операция — """Ensures that adding duplicate struct function params raises."""
360 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
361 Вызывает BlueprintTools.add_struct_function_param( graph, 'MyHitInput', unreal.HitResult.static_struct(), True)
363 В контексте — with self.assertToolRaisesRuntimeError()
364   Вызывает BlueprintTools.add_struct_function_param( graph, 'MyHitInput', unreal.HitResult.static_struct(), True)
366 Вызывает BlueprintTools.add_struct_function_param( graph, 'MyHitOutput', unreal.HitResult.static_struct(), False)
368 В контексте — with self.assertToolRaisesRuntimeError()
369   Вызывает BlueprintTools.add_struct_function_param( graph, 'MyHitOutput', unreal.HitResult.static_struct(), False)
```

<a id="sym-2109670"></a>

## test_add_member_object_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 372 · function

```
test_add_member_object_variable(self)
```

AST · строки 372–382

```
373 Операция — """Ensures that we can add an object reference member variable and that it invalidates the cache."""
374 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
375 Записывает в graph_key значение graph.get_path_name()
376 Вызывает BlueprintTools.find_node_types(graph, '')
377 Вызывает self.assertIn(graph_key, _BlueprintCache._graph_node_types)
378 Вызывает BlueprintTools.add_object_variable(self.blueprint, 'MyActor', unreal.Actor.static_class())
379 Вызывает self.assertNotIn(graph_key, _BlueprintCache._graph_node_types)
380 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
381 Записывает в cdo значение unreal.get_default_object(self.blueprint.generated_class())
382 Вызывает self.assertIsNone(cdo.get_editor_property('MyActor'))
```

<a id="sym-2109671"></a>

## test_set_variable_instance_editable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 384 · function

```
test_set_variable_instance_editable(self)
```

AST · строки 384–388

```
385 Операция — """Ensures that instance editable can be toggled on a member variable."""
386 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyInt', 'int')
387 Вызывает BlueprintTools.set_variable_instance_editable(self.blueprint, 'MyInt', True)
388 Вызывает BlueprintTools.set_variable_instance_editable(self.blueprint, 'MyInt', False)
```

<a id="sym-2109672"></a>

## test_set_variable_replication

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 390 · function

```
test_set_variable_replication(self)
```

AST · строки 390–407

```
391 Операция — """Ensures that replication mode can be set and read back on a member variable."""
392 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyInt', 'int')
393 Вызывает self.assertEqual( BlueprintTools.get_variable_replication(self.blueprint, 'MyInt'), unreal.BlueprintVariableReplication.NONE)
397 Вызывает BlueprintTools.set_variable_replication( self.blueprint, 'MyInt', unreal.BlueprintVariableReplication.REPLICATED)
399 Вызывает self.assertEqual( BlueprintTools.get_variable_replication(self.blueprint, 'MyInt'), unreal.BlueprintVariableReplication.REPLICATED)
403 Вызывает BlueprintTools.set_variable_replication( self.blueprint, 'MyInt', unreal.BlueprintVariableReplication.NONE)
405 Вызывает self.assertEqual( BlueprintTools.get_variable_replication(self.blueprint, 'MyInt'), unreal.BlueprintVariableReplication.NONE)
```

<a id="sym-2109673"></a>

## test_set_variable_replication_rep_notify

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 409 · function

```
test_set_variable_replication_rep_notify(self)
```

AST · строки 409–418

```
410 Операция — """Ensures that RepNotify creates an OnRep_ function and reads back correctly."""
411 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyInt', 'int')
412 Вызывает BlueprintTools.set_variable_replication( self.blueprint, 'MyInt', unreal.BlueprintVariableReplication.REP_NOTIFY)
414 Вызывает self.assertEqual( BlueprintTools.get_variable_replication(self.blueprint, 'MyInt'), unreal.BlueprintVariableReplication.REP_NOTIFY)
417 Записывает в graph_names значение [g.get_name() for g in BlueprintTools.list_graphs(self.blueprint)]
418 Вызывает self.assertIn('OnRep_MyInt', graph_names)
```

<a id="sym-2109674"></a>

## test_set_variable_replication_missing

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 420 · function

```
test_set_variable_replication_missing(self)
```

AST · строки 420–426

```
421 Операция — """Ensures that get/set replication on a missing variable raises."""
422 В контексте — with self.assertToolRaisesRuntimeError()
423   Вызывает BlueprintTools.set_variable_replication( self.blueprint, 'DoesNotExist', unreal.BlueprintVariableReplication.REPLICATED)
425 В контексте — with self.assertToolRaisesRuntimeError()
426   Вызывает BlueprintTools.get_variable_replication(self.blueprint, 'DoesNotExist')
```

<a id="sym-2109675"></a>

## test_remove_member_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 428 · function

```
test_remove_member_variable(self)
```

AST · строки 428–439

```
429 Операция — """Ensures that add_variable and remove_variable each invalidate the cache."""
430 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
431 Записывает в graph_key значение graph.get_path_name()
432 Вызывает BlueprintTools.find_node_types(graph, '')
433 Вызывает self.assertIn(graph_key, _BlueprintCache._graph_node_types)
434 Вызывает BlueprintTools.add_variable(self.blueprint, 'ToRemove', 'int')
435 Вызывает self.assertNotIn(graph_key, _BlueprintCache._graph_node_types)
436 Вызывает BlueprintTools.find_node_types(graph, '')
437 Вызывает self.assertIn(graph_key, _BlueprintCache._graph_node_types)
438 Вызывает BlueprintTools.remove_variable(self.blueprint, 'ToRemove')
439 Вызывает self.assertNotIn(graph_key, _BlueprintCache._graph_node_types)
```

<a id="sym-2109676"></a>

## test_remove_member_variable_missing

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 441 · function

```
test_remove_member_variable_missing(self)
```

AST · строки 441–444

```
442 Операция — """Ensures that removing a non-existent member variable raises."""
443 В контексте — with self.assertToolRaisesRuntimeError()
444   Вызывает BlueprintTools.remove_variable(self.blueprint, 'DoesNotExist')
```

<a id="sym-2109677"></a>

## test_add_local_variable_types

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 446 · function

```
test_add_local_variable_types(self)
```

AST · строки 446–462

```
447 Операция — """Ensures that we can add local variables of various types."""
448 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
449 Цикл — for var_name, type_name in [ ('LocalBool', 'bool'), ('LocalInt', 'int'), ('LocalFloat', 'float'), ('LocalString', 'string'), ('LocalVector', 'Vector'), ]
456   Вызывает BlueprintTools.add_variable(self.blueprint, var_name, type_name, graph=graph)
457 Записывает в local_names значение BlueprintTools.list_variables(self.blueprint, graph=graph)
458 Вызывает self.assertIn('LocalBool', local_names)
459 Вызывает self.assertIn('LocalInt', local_names)
460 Вызывает self.assertIn('LocalFloat', local_names)
461 Вызывает self.assertIn('LocalString', local_names)
462 Вызывает self.assertIn('LocalVector', local_names)
```

<a id="sym-2109678"></a>

## test_add_local_object_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 464 · function

```
test_add_local_object_variable(self)
```

AST · строки 464–469

```
465 Операция — """Ensures that we can add a local object reference variable to a function graph."""
466 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
467 Вызывает BlueprintTools.add_object_variable( self.blueprint, 'LocalActor', unreal.Actor.static_class(), graph=graph)
469 Вызывает self.assertIn('LocalActor', BlueprintTools.list_variables(self.blueprint, graph=graph))
```

<a id="sym-2109679"></a>

## test_remove_local_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 471 · function

```
test_remove_local_variable(self)
```

AST · строки 471–476

```
472 Операция — """Ensures that a local variable can be successfully removed from a function graph."""
473 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
474 Вызывает BlueprintTools.add_variable(self.blueprint, 'ToRemove', 'int', graph=graph)
475 Вызывает BlueprintTools.remove_variable(self.blueprint, 'ToRemove', graph=graph)
476 Вызывает self.assertNotIn('ToRemove', BlueprintTools.list_variables(self.blueprint, graph=graph))
```

<a id="sym-2109680"></a>

## test_remove_local_variable_missing

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 478 · function

```
test_remove_local_variable_missing(self)
```

AST · строки 478–482

```
479 Операция — """Ensures that removing a non-existent local variable raises."""
480 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
481 В контексте — with self.assertToolRaisesRuntimeError()
482   Вызывает BlueprintTools.remove_variable(self.blueprint, 'DoesNotExist', graph)
```

<a id="sym-2109681"></a>

## test_list_member_variables

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 484 · function

```
test_list_member_variables(self)
```

AST · строки 484–491

```
485 Операция — """Ensures that list_variables returns member variables defined on the Blueprint."""
486 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyInt', 'int')
487 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyFloat', 'float')
488 Записывает в names значение BlueprintTools.list_variables(self.blueprint)
489 Вызывает self.assertIn('MyInt', names)
490 Вызывает self.assertIn('MyFloat', names)
491 Вызывает self.assertEqual(len(names), 2)
```

<a id="sym-2109682"></a>

## test_list_local_variables

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 493 · function

```
test_list_local_variables(self)
```

AST · строки 493–501

```
494 Операция — """Ensures that list_variables returns local variables when a graph is provided."""
495 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
496 Вызывает BlueprintTools.add_variable(self.blueprint, 'LocalInt', 'int', graph=graph)
497 Вызывает BlueprintTools.add_variable(self.blueprint, 'LocalFloat', 'float', graph=graph)
498 Записывает в names значение BlueprintTools.list_variables(self.blueprint, graph=graph)
499 Вызывает self.assertIn('LocalInt', names)
500 Вызывает self.assertIn('LocalFloat', names)
501 Вызывает self.assertEqual(len(names), 2)
```

<a id="sym-2109683"></a>

## test_get_class_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 503 · function

```
test_get_class_blueprint(self)
```

AST · строки 503–509

```
504 Операция — """Ensures get_class returns the generated class for a Blueprint, not the Blueprint class."""
505 Записывает в cls значение ObjectTools.get_class(self.blueprint)
506 Вызывает self.assertIsInstance(cls, unreal.Class)
507 Вызывает self.assertEqual(cls, self.blueprint.generated_class())
509 Вызывает self.assertNotEqual(cls, self.blueprint.get_class())
```

<a id="sym-2109684"></a>

## test_list_properties_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 511 · function

```
test_list_properties_blueprint(self)
```

AST · строки 511–517

```
512 Операция — """Ensures list_properties returns properties of the generated class for a Blueprint."""
514 Записывает в properties_json значение ObjectTools.list_properties(self.blueprint)
515 Записывает в properties значение json.loads(properties_json)
516 Вызывает self.assertIsInstance(properties, dict)
517 Вызывает self.assertGreater(len(properties), 0)
```

<a id="sym-2109685"></a>

## test_get_properties_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 519 · function

```
test_get_properties_blueprint(self)
```

AST · строки 519–525

```
520 Операция — """Ensures get_properties reads from the Blueprint CDO, not the Blueprint asset itself."""
521 Вызывает BlueprintTools.add_variable(self.blueprint, 'TestFloat', 'float')
522 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
523 Записывает в result значение ObjectTools.get_properties(self.blueprint, ['TestFloat'])
524 Записывает в props значение json.loads(result)
525 Вызывает self.assertIn('TestFloat', props)
```

<a id="sym-2109686"></a>

## test_set_properties_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 527 · function

```
test_set_properties_blueprint(self)
```

AST · строки 527–534

```
528 Операция — """Ensures set_properties writes to the Blueprint CDO, not the Blueprint asset itself."""
529 Вызывает BlueprintTools.add_variable(self.blueprint, 'TestFloat', 'float')
530 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
531 Вызывает self.assertTrue(ObjectTools.set_properties(self.blueprint, json.dumps({'TestFloat': 42.0})))
532 Записывает в result значение ObjectTools.get_properties(self.blueprint, ['TestFloat'])
533 Записывает в props значение json.loads(result)
534 Вызывает self.assertEqual(props['TestFloat'], 42.0)
```

<a id="sym-2109687"></a>

## _add_variable_and_get_property

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 536 · function

```
Any _add_variable_and_get_property(self, name: str, type_name: str)
```

AST · строки 536–541

```
537 Операция — """Helper that adds a member variable and then ensure it appears in properties."""
538 Операция — assert self.blueprint
539 Вызывает BlueprintTools.add_variable(self.blueprint, name, type_name)
540 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
541 Возвращает unreal.get_default_object(self.blueprint.generated_class()).get_editor_property(name)
```

<a id="sym-2109688"></a>

## test_add_function_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 543 · function

```
test_add_function_graph(self)
```

AST · строки 543–555

```
544 Операция — """Ensures that we can add a function graph to a blueprint and that it invalidates the cache."""
545 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
546 Записывает в event_graph_key значение event_graph.get_path_name()
547 Вызывает BlueprintTools.find_node_types(event_graph, '')
548 Вызывает self.assertIn(event_graph_key, _BlueprintCache._graph_node_types)
549 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
550 Вызывает self.assertNotIn(event_graph_key, _BlueprintCache._graph_node_types)
551 Вызывает self.assertIsNotNone(graph)
552 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'MyFunction')
553 Вызывает self.assertIsNotNone(graph)
554 Записывает в graphs значение BlueprintTools.list_graphs(self.blueprint)
555 Вызывает self.assertIn(graph, graphs)
```

<a id="sym-2109689"></a>

## test_remove_function_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 557 · function

```
test_remove_function_graph(self)
```

AST · строки 557–568

```
558 Операция — """Ensures that we can remove a function graph from a blueprint and that it invalidates the cache."""
559 Вызывает BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
560 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
561 Записывает в event_graph_key значение event_graph.get_path_name()
562 Вызывает BlueprintTools.find_node_types(event_graph, '')
563 Вызывает self.assertIn(event_graph_key, _BlueprintCache._graph_node_types)
564 Вызывает BlueprintTools.remove_function_graph(self.blueprint, 'MyFunction')
565 Вызывает self.assertNotIn(event_graph_key, _BlueprintCache._graph_node_types)
566 Записывает в graphs значение BlueprintTools.list_graphs(self.blueprint)
567 Записывает в graph_names значение [g.get_name() for g in graphs]
568 Вызывает self.assertNotIn('MyFunction', graph_names)
```

<a id="sym-2109690"></a>

## test_list_graphs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 570 · function

```
test_list_graphs(self)
```

AST · строки 570–579

```
571 Операция — """Ensures that we can list all graphs in a blueprint."""
572 Записывает в graphs значение BlueprintTools.list_graphs(self.blueprint)
573 Вызывает self.assertGreater(len(graphs), 0)
574 Записывает в graph_names значение [g.get_name() for g in graphs]
575 Вызывает self.assertIn('EventGraph', graph_names)
576 Вызывает BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
577 Записывает в graphs значение BlueprintTools.list_graphs(self.blueprint)
578 Записывает в graph_names значение [g.get_name() for g in graphs]
579 Вызывает self.assertIn('MyFunction', graph_names)
```

<a id="sym-2109691"></a>

## test_add_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 581 · function

```
test_add_function_param(self)
```

AST · строки 581–595

```
582 Операция — """Ensures that we can add an input and output params to a function graph."""
583 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
584 Записывает в pin значение BlueprintTools.add_function_param(graph, 'MyInput', 'float', True)
585 Вызывает self.assertIsNotNone(pin)
586 Вызывает BlueprintTools.set_pin_value(pin, '1.0')
587 Записывает в nodes значение BlueprintTools.find_nodes(graph)
588 Записывает в node_info значение BlueprintTools._get_node_info(nodes[0])
589 Вызывает self.assertIn('MyInput', [pin_info.name for pin_info in node_info.output_pins])
590 Вызывает self.assertIn('1.0', [pin_info.value for pin_info in node_info.output_pins])
591 Записывает в result_pin значение BlueprintTools.add_function_param(graph, 'MyOutput', 'float', False)
592 Вызывает self.assertIsNotNone(result_pin)
593 Записывает в nodes значение BlueprintTools.find_nodes(graph)
594 Записывает в node_info значение BlueprintTools._get_node_info(nodes[1])
595 Вызывает self.assertIn('MyOutput', [pin_info.name for pin_info in node_info.input_pins])
```

<a id="sym-2109692"></a>

## test_remove_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 597 · function

```
test_remove_function_param(self)
```

AST · строки 597–611

```
598 Операция — """Ensures that we can remove an param from a function graph."""
599 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
600 Вызывает BlueprintTools.add_function_param(graph, 'MyInput', 'float', True)
601 Вызывает BlueprintTools.remove_function_param(graph, 'MyInput', True)
602 Записывает в nodes значение BlueprintTools.find_nodes(graph)
603 Записывает в node_info значение BlueprintTools._get_node_info(nodes[0])
604 Вызывает self.assertNotIn('MyInput', [pin_info.name for pin_info in node_info.output_pins])
605 Вызывает self.assertNotIn('1.0', [pin_info.value for pin_info in node_info.output_pins])
606 Вызывает BlueprintTools.add_function_param(graph, 'MyOutput', 'float', False)
607 Вызывает BlueprintTools.remove_function_param(graph, 'MyOutput', False)
608 Записывает в nodes значение BlueprintTools.find_nodes(graph)
609 Записывает в node_info значение BlueprintTools._get_node_info(nodes[1])
610 Вызывает self.assertNotIn('MyOutput', [pin_info.name for pin_info in node_info.input_pins])
611 Вызывает self.assertNotIn('1.0', [pin_info.value for pin_info in node_info.input_pins])
```

<a id="sym-2109693"></a>

## test_remove_function_param_missing_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 613 · function

```
test_remove_function_param_missing_raises(self)
```

AST · строки 613–617

```
614 Операция — """Ensures that removing a non-existent function param raises."""
615 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
616 В контексте — with self.assertToolRaisesRuntimeError()
617   Вызывает BlueprintTools.remove_function_param(graph, 'DoesNotExist', True)
```

<a id="sym-2109694"></a>

## test_add_object_function_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 619 · function

```
test_add_object_function_params(self)
```

AST · строки 619–633

```
620 Операция — """Ensures that we can add an object reference params to a function graph."""
621 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
622 Записывает в pin значение BlueprintTools.add_object_function_param(graph, 'MyActorInput', unreal.Actor.static_class(), True)
623 Вызывает self.assertIsNotNone(pin)
624 Записывает в nodes значение BlueprintTools.find_nodes(graph)
625 Записывает в node_info значение BlueprintTools._get_node_info(nodes[0])
626 Вызывает self.assertIn('MyActorInput', [pin_info.name for pin_info in node_info.output_pins])
627 Вызывает self.assertIn('Actor Object Reference', [pin_info.type_id for pin_info in node_info.output_pins])
628 Записывает в pin значение BlueprintTools.add_object_function_param(graph, 'MyActorOutput', unreal.Actor.static_class(), False)
629 Вызывает self.assertIsNotNone(pin)
630 Записывает в nodes значение BlueprintTools.find_nodes(graph)
631 Записывает в node_info значение BlueprintTools._get_node_info(nodes[1])
632 Вызывает self.assertIn('MyActorOutput', [pin_info.name for pin_info in node_info.input_pins])
633 Вызывает self.assertIn('Actor Object Reference', [pin_info.type_id for pin_info in node_info.input_pins])
```

<a id="sym-2109695"></a>

## test_add_duplicate_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 635 · function

```
test_add_duplicate_params(self)
```

AST · строки 635–643

```
636 Операция — """Ensures that adding duplicate function params raises."""
637 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
638 Вызывает BlueprintTools.add_function_param(graph, 'MyInput', 'float', True)
639 В контексте — with self.assertToolRaisesRuntimeError()
640   Вызывает BlueprintTools.add_function_param(graph, 'MyInput', 'float', True)
641 Вызывает BlueprintTools.add_function_param(graph, 'MyOutput', 'float', False)
642 В контексте — with self.assertToolRaisesRuntimeError()
643   Вызывает BlueprintTools.add_function_param(graph, 'MyOutput', 'float', False)
```

<a id="sym-2109696"></a>

## test_add_duplicate_object_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 645 · function

```
test_add_duplicate_object_params(self)
```

AST · строки 645–653

```
646 Операция — """Ensures that adding duplicate object function params raises."""
647 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
648 Вызывает BlueprintTools.add_object_function_param(graph, 'MyActorInput', unreal.Actor.static_class(), True)
649 В контексте — with self.assertToolRaisesRuntimeError()
650   Вызывает BlueprintTools.add_object_function_param(graph, 'MyActorInput', unreal.Actor.static_class(), True)
651 Вызывает BlueprintTools.add_object_function_param(graph, 'MyActorOutput', unreal.Actor.static_class(), False)
652 В контексте — with self.assertToolRaisesRuntimeError()
653   Вызывает BlueprintTools.add_object_function_param(graph, 'MyActorOutput', unreal.Actor.static_class(), False)
```

<a id="sym-2109697"></a>

## test_add_duplicate_function_graphs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 655 · function

```
test_add_duplicate_function_graphs(self)
```

AST · строки 655–659

```
656 Операция — """Adding a function graph by an existing name returns that graph."""
657 Записывает в first значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
658 Записывает в second значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
659 Вызывает self.assertEqual(first, second)
```

<a id="sym-2109698"></a>

## test_list_events_surfaces_inherited

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 661 · function

```
test_list_events_surfaces_inherited(self)
```

AST · строки 661–667

```
662 Операция — """Ensures list_events surfaces inherited BlueprintEvents on the parent class."""
663 Записывает в events значение BlueprintTools.list_events(self.blueprint)
664 Записывает в receive_damage значение next( (e for e in events if str(e.name) == 'ReceiveAnyDamage'), None)
666 Вызывает self.assertIsNotNone(receive_damage)
667 Вызывает self.assertFalse(receive_damage.is_implemented)
```

<a id="sym-2109699"></a>

## test_list_functions_returns_info_entries

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 669 · function

```
test_list_functions_returns_info_entries(self)
```

AST · строки 669–675

```
670 Операция — """Ensures list_functions returns entries shaped like BlueprintFunctionInfo."""
671 Записывает в functions значение BlueprintTools.list_functions(self.blueprint)
672 Цикл — for info in functions
673   Вызывает self.assertIsInstance(info, unreal.BlueprintFunctionInfo)
674   Вызывает self.assertIsInstance(info.name, unreal.Name)
675   Вызывает self.assertIsInstance(info.is_implemented, bool)
```

<a id="sym-2109700"></a>

## test_add_function_graph_event_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 677 · function

```
test_add_function_graph_event_raises(self)
```

AST · строки 677–682

```
678 Операция — """add_function_graph rejects event-shape inherited names with a clear error."""
679 Записывает в events значение BlueprintTools.list_events(self.blueprint)
680 Вызывает self.assertIn('ReceiveAnyDamage', {str(e.name) for e in events if not e.is_implemented})
681 В контексте — with self.assertToolRaisesRuntimeError()
682   Вызывает BlueprintTools.add_function_graph(self.blueprint, 'ReceiveAnyDamage')
```

<a id="sym-2109701"></a>

## test_add_function_graph_override

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 684 · function

```
test_add_function_graph_override(self)
```

AST · строки 684–697

```
685 Операция — """Ensures a name matching an inherited overridable function produces a function-graph override."""
686 Записывает в functions значение BlueprintTools.list_functions(self.blueprint)
687 Записывает в overridable значение [f for f in functions if not f.is_implemented]
688 Если not overridable
689   Вызывает self.skipTest('No non-event overridable functions on Actor parent class')
690 Записывает в target значение str(overridable[0].name)
691 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, target)
692 Вызывает self.assertIsNotNone(graph)
693 Вызывает self.assertEqual(graph.get_name(), target)
694 Записывает в remaining значение BlueprintTools.list_functions(self.blueprint)
695 Записывает в match значение next((f for f in remaining if str(f.name) == target), None)
696 Вызывает self.assertIsNotNone(match)
697 Вызывает self.assertTrue(match.is_implemented)
```

<a id="sym-2109702"></a>

## test_add_function_graph_override_idempotent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 699 · function

```
test_add_function_graph_override_idempotent(self)
```

AST · строки 699–708

```
700 Операция — """Ensures repeated add_function_graph calls on the same overridable return the existing graph."""
701 Записывает в functions значение BlueprintTools.list_functions(self.blueprint)
702 Записывает в overridable значение [f for f in functions if not f.is_implemented]
703 Если not overridable
704   Вызывает self.skipTest('No non-event overridable functions on Actor parent class')
705 Записывает в target значение str(overridable[0].name)
706 Записывает в first значение BlueprintTools.add_function_graph(self.blueprint, target)
707 Записывает в second значение BlueprintTools.add_function_graph(self.blueprint, target)
708 Вызывает self.assertEqual(first, second)
```

<a id="sym-2109703"></a>

## test_add_event_inherited_override

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 710 · function

```
test_add_event_inherited_override(self)
```

AST · строки 710–718

```
711 Операция — """add_event creates a K2Node_Event override for an inherited event name."""
712 Записывает в node значение BlueprintTools.add_event(self.blueprint, 'ReceiveAnyDamage')
713 Вызывает self.assertIsInstance(node, unreal.K2Node_Event)
714 Вызывает self.assertNotIsInstance(node, unreal.K2Node_CustomEvent)
715 Записывает в events значение BlueprintTools.list_events(self.blueprint)
716 Записывает в match значение next((e for e in events if str(e.name) == 'ReceiveAnyDamage'), None)
717 Вызывает self.assertIsNotNone(match)
718 Вызывает self.assertTrue(match.is_implemented)
```

<a id="sym-2109704"></a>

## test_add_event_inherited_override_idempotent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 720 · function

```
test_add_event_inherited_override_idempotent(self)
```

AST · строки 720–724

```
721 Операция — """Repeated add_event for the same inherited event returns the existing node."""
722 Записывает в first значение BlueprintTools.add_event(self.blueprint, 'ReceiveAnyDamage')
723 Записывает в second значение BlueprintTools.add_event(self.blueprint, 'ReceiveAnyDamage')
724 Вызывает self.assertEqual(first, second)
```

<a id="sym-2109705"></a>

## test_add_event_custom

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 726 · function

```
test_add_event_custom(self)
```

AST · строки 726–730

```
727 Операция — """add_event creates a K2Node_CustomEvent when the name is not inherited."""
728 Записывает в node значение BlueprintTools.add_event(self.blueprint, 'OnMyCustomEvent')
729 Вызывает self.assertIsInstance(node, unreal.K2Node_CustomEvent)
730 Вызывает self.assertIn('OnMyCustomEvent', node.get_node_title())
```

<a id="sym-2109706"></a>

## test_add_event_function_shape_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 732 · function

```
test_add_event_function_shape_raises(self)
```

AST · строки 732–740

```
733 Операция — """add_event refuses inherited function-shape names with a clear error."""
734 Записывает в functions значение BlueprintTools.list_functions(self.blueprint)
735 Записывает в overridable значение [f for f in functions if not f.is_implemented]
736 Если not overridable
737   Вызывает self.skipTest('No non-event overridable functions on Actor parent class')
738 Записывает в target значение str(overridable[0].name)
739 В контексте — with self.assertToolRaisesRuntimeError()
740   Вызывает BlueprintTools.add_event(self.blueprint, target)
```

<a id="sym-2109707"></a>

## _add_sphere_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 742 · function

```
_add_sphere_component(self)
```

AST · строки 742–748

```
743 Операция — """Helper that adds a SphereComponent to the test blueprint and returns it."""
744 Вызывает ActorTools.add_component(self.blueprint, unreal.SphereComponent.static_class(), 'TestSphere')
745 Записывает в cdo значение BlueprintTools.get_default_object(self.blueprint)
746 Записывает в components значение ActorTools.get_components(cdo, unreal.SphereComponent.static_class())
747 Вызывает self.assertEqual(len(components), 1)
748 Возвращает components[0]
```

<a id="sym-2109708"></a>

## test_list_component_events

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 750 · function

```
test_list_component_events(self)
```

AST · строки 750–757

```
751 Операция — """Ensures list_component_events returns delegate events for a component."""
752 Записывает в sphere значение self._add_sphere_component()
753 Записывает в events значение BlueprintTools.list_component_events(sphere)
754 Вызывает self.assertGreater(len(events), 0)
755 Вызывает self.assertIn(unreal.Name('OnComponentBeginOverlap'), events)
756 Вызывает self.assertIn(unreal.Name('OnComponentEndOverlap'), events)
757 Вызывает self.assertIn(unreal.Name('OnComponentHit'), events)
```

<a id="sym-2109709"></a>

## test_add_component_bound_event

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 759 · function

```
test_add_component_bound_event(self)
```

AST · строки 759–766

```
760 Операция — """Ensures add_component_bound_event creates a node in the event graph."""
761 Записывает в sphere значение self._add_sphere_component()
762 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
763 Записывает в node значение BlueprintTools.add_component_bound_event(sphere, 'OnComponentBeginOverlap', event_graph)
764 Вызывает self.assertIsNotNone(node)
765 Записывает в nodes значение BlueprintTools.find_nodes(event_graph)
766 Вызывает self.assertIn(node, nodes)
```

<a id="sym-2109710"></a>

## test_get_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 768 · function

```
test_get_parent(self)
```

AST · строки 768–772

```
769 Операция — """Ensures get_parent returns the parent class of a Blueprint."""
770 Записывает в parent значение BlueprintTools.get_parent(self.blueprint)
771 Вызывает self.assertIsInstance(parent, unreal.Class)
772 Вызывает self.assertEqual(parent, unreal.Actor.static_class())
```

<a id="sym-2109711"></a>

## test_set_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 774 · function

```
test_set_parent(self)
```

AST · строки 774–777

```
775 Операция — """Ensures set_parent reparents the Blueprint to the new class."""
776 Вызывает BlueprintTools.set_parent(self.blueprint, unreal.Pawn.static_class())
777 Вызывает self.assertEqual(BlueprintTools.get_parent(self.blueprint), unreal.Pawn.static_class())
```

<a id="sym-2109712"></a>

## test_set_parent_invalid_class_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 779 · function

```
test_set_parent_invalid_class_raises(self)
```

AST · строки 779–782

```
780 Операция — """Ensures set_parent with an invalid class raises."""
781 В контексте — with self.assertToolRaisesRuntimeError()
782   Вызывает BlueprintTools.set_parent(self.blueprint, None)
```

<a id="sym-2109713"></a>

## test_add_component_bound_event_no_duplicate

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 784 · function

```
test_add_component_bound_event_no_duplicate(self)
```

AST · строки 784–792

```
785 Операция — """Ensures calling add_component_bound_event twice returns the same node."""
786 Записывает в sphere значение self._add_sphere_component()
787 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
788 Записывает в node1 значение BlueprintTools.add_component_bound_event(sphere, 'OnComponentBeginOverlap', event_graph)
789 Записывает в node2 значение BlueprintTools.add_component_bound_event(sphere, 'OnComponentBeginOverlap', event_graph)
790 Вызывает self.assertEqual(node1, node2)
791 Записывает в nodes значение BlueprintTools.find_nodes(event_graph)
792 Вызывает self.assertEqual(sum(1 for n in nodes if n == node1), 1)
```

<a id="sym-2109714"></a>

## test_event_dispatchers

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 794 · function

```
test_event_dispatchers(self)
```

AST · строки 794–811

```
795 Операция — """Ensures event dispatchers can be added, listed, removed, and that remove_function_graph works."""
796 Вызывает self.assertEqual(BlueprintTools.list_event_dispatchers(self.blueprint), [])
797 Записывает в sig_graph значение BlueprintTools.add_event_dispatcher(self.blueprint, 'OnDamaged')
798 Вызывает self.assertIsInstance(sig_graph, unreal.EdGraph)
799 Вызывает self.assertEqual(sig_graph.get_name(), 'OnDamaged')
800 Вызывает BlueprintTools.add_event_dispatcher(self.blueprint, 'OnHealed')
801 Записывает в dispatcher_graphs значение BlueprintTools.list_event_dispatchers(self.blueprint)
802 Записывает в dispatcher_names значение [g.get_name() for g in dispatcher_graphs]
803 Вызывает self.assertIn('OnDamaged', dispatcher_names)
804 Вызывает self.assertIn('OnHealed', dispatcher_names)
805 В контексте — with self.assertToolRaisesRuntimeError()
806   Вызывает BlueprintTools.add_event_dispatcher(self.blueprint, 'OnDamaged')
807 Вызывает BlueprintTools.remove_function_graph(self.blueprint, 'OnDamaged')
808 Вызывает self.assertNotIn('OnDamaged', [g.get_name() for g in BlueprintTools.list_event_dispatchers(self.blueprint)])
809 В контексте — with self.assertToolRaisesRuntimeError()
810   Вызывает BlueprintTools.remove_function_graph(self.blueprint, 'OnDamaged')
811 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
```

<a id="sym-2109715"></a>

## test_dispatcher_parameters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 813 · function

```
test_dispatcher_parameters(self)
```

AST · строки 813–838

```
814 Операция — """Ensures parameters can be added/removed on a dispatcher via the graph API."""
815 Вложенное определение — def param_names(graph):
819 Записывает в sig_graph значение BlueprintTools.add_event_dispatcher(self.blueprint, 'OnDamaged')
820 Вызывает self.assertEqual(param_names(sig_graph), [])
821 Вызывает BlueprintTools.add_function_param(sig_graph, 'Amount', 'int', True)
822 Вызывает BlueprintTools.add_function_param(sig_graph, 'Location', 'Vector', True)
823 Вызывает BlueprintTools.add_struct_function_param(sig_graph, 'Hit', unreal.HitResult.static_struct(), True)
824 Вызывает BlueprintTools.add_object_function_param(sig_graph, 'Target', unreal.Actor.static_class(), True)
825 Записывает в params значение param_names(sig_graph)
826 Вызывает self.assertIn('Amount', params)
827 Вызывает self.assertIn('Location', params)
828 Вызывает self.assertIn('Hit', params)
829 Вызывает self.assertIn('Target', params)
830 В контексте — with self.assertToolRaisesRuntimeError()
831   Вызывает BlueprintTools.add_function_param(sig_graph, 'Amount', 'int', True)
832 В контексте — with self.assertToolRaisesRuntimeError()
833   Вызывает BlueprintTools.add_function_param(sig_graph, 'Out', 'int', False)
834 Вызывает BlueprintTools.remove_function_param(sig_graph, 'Amount', True)
835 Вызывает self.assertNotIn('Amount', param_names(sig_graph))
836 В контексте — with self.assertToolRaisesRuntimeError()
837   Вызывает BlueprintTools.remove_function_param(sig_graph, 'Amount', True)
838 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
```

<a id="sym-2109716"></a>

## test_dispatcher_parameters::param_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 815 · function

```
test_dispatcher_parameters::param_names(graph)
```

AST · строки 815–817

```
816 Записывает в info значение BlueprintTools.get_node_infos(BlueprintTools.find_nodes(graph))
817 Возвращает [p.name for p in info[0].output_pins if p.name != 'then']
```

<a id="sym-2109717"></a>

## test_dispatcher_event_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 840 · function

```
test_dispatcher_event_node(self)
```

AST · строки 840–853

```
841 Операция — """Ensures a dispatcher event node can be created via create_node and the BP compiles."""
842 Записывает в sig_graph значение BlueprintTools.add_event_dispatcher(self.blueprint, 'OnDamaged')
843 Вызывает BlueprintTools.add_function_param(sig_graph, 'Amount', 'int', True)
844 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
845 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
846 Записывает в node значение BlueprintTools.create_node(event_graph, 'Default|EventDispatcherOnDamaged', unreal.IntPoint(0, 0))
847 Вызывает self.assertIsInstance(node, unreal.EdGraphNode)
848 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
849 В контексте — with self.assertToolRaisesRuntimeError()
850   Вызывает BlueprintTools.create_node(event_graph, 'Default|EventDispatcherNoSuch', unreal.IntPoint(0, 0))
852 Записывает в node_types значение BlueprintTools.find_node_types(event_graph, 'EventDispatcher')
853 Вызывает self.assertIn('Default|EventDispatcherOnDamaged', node_types)
```

<a id="sym-2109718"></a>

## test_create_node_named_custom_event

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 855 · function

```
test_create_node_named_custom_event(self)
```

AST · строки 855–862

```
856 Операция — """Ensures 'AddEvent|Custom|<name>' creates a custom event with that name."""
857 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
858 Записывает в node значение BlueprintTools.create_node(graph, 'AddEvent|Custom|OnMyCustomEvent', unreal.IntPoint(100, 100))
859 Вызывает self.assertIsInstance(node, unreal.K2Node_CustomEvent)
860 Вызывает self.assertIn('OnMyCustomEvent', node.get_node_title())
861 Вызывает self.assertEqual(BlueprintTools._get_node_info(node).type_id, 'AddEvent|Custom|OnMyCustomEvent')
862 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
```

<a id="sym-2109719"></a>

## test_create_node_default_custom_event

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 864 · function

```
test_create_node_default_custom_event(self)
```

AST · строки 864–869

```
865 Операция — """Ensures the action database's 'Add Custom Event...' spawner creates a default-named custom event."""
866 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
867 Записывает в node значение BlueprintTools.create_node(graph, 'AddEvent|AddCustomEvent...', unreal.IntPoint(100, 100))
868 Вызывает self.assertIsInstance(node, unreal.K2Node_CustomEvent)
869 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
```

<a id="sym-2109720"></a>

## test_create_node_inherited_event_override

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 871 · function

```
test_create_node_inherited_event_override(self)
```

AST · строки 871–878

```
872 Операция — """Ensures an inherited event installs as an override event node, not a custom event."""
873 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
874 Записывает в node значение BlueprintTools.create_node(graph, 'AddEvent|EventBeginPlay', unreal.IntPoint(100, 100))
875 Вызывает self.assertIsInstance(node, unreal.K2Node_Event)
876 Вызывает self.assertNotIsInstance(node, unreal.K2Node_CustomEvent)
877 Вызывает self.assertIn('BeginPlay', node.get_node_title())
878 Вызывает self.assertEqual(BlueprintTools._get_node_info(node).type_id, 'AddEvent|EventBeginPlay')
```

<a id="sym-2109721"></a>

## test_create_node_declaring_class_function

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 880 · function

```
test_create_node_declaring_class_function(self)
```

AST · строки 880–896

```
881 Операция — """declaring_class picks the correct Blueprint function when siblings share the same name."""
882 Записывает в self.sibling_blueprint значение BlueprintTools.create(self.test_folder, 'SiblingBP', unreal.Actor.static_class())
883 Вызывает BlueprintTools.add_function_graph(self.blueprint, 'SharedFunc')
884 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
885 Вызывает BlueprintTools.add_function_graph(self.sibling_blueprint, 'SharedFunc')
886 Вызывает BlueprintTools.compile_blueprint(self.sibling_blueprint)
887 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
889 Записывает в matching значение BlueprintTools.find_node_types(event_graph, 'SharedFunc')
890 Вызывает self.assertGreater(len(matching), 0, f'No type_id found for SharedFunc; available: {matching}')
891 Записывает в type_id значение matching[0]
892 Записывает в node значение BlueprintTools.create_node( event_graph, type_id, unreal.IntPoint(0, 0), declaring_class=self.blueprint.generated_class())
895 Вызывает self.assertIsInstance(node, unreal.EdGraphNode)
896 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
```

<a id="sym-2109722"></a>

## test_create_node_declaring_class_wrong_class_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 898 · function

```
test_create_node_declaring_class_wrong_class_raises(self)
```

AST · строки 898–912

```
899 Операция — """declaring_class filters out functions not owned by that class, causing a RuntimeError."""
900 Записывает в self.sibling_blueprint значение BlueprintTools.create(self.test_folder, 'SiblingBP', unreal.Actor.static_class())
901 Вызывает BlueprintTools.add_function_graph(self.sibling_blueprint, 'BOnlyFunc')
902 Вызывает BlueprintTools.compile_blueprint(self.sibling_blueprint)
903 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
905 Записывает в matching значение BlueprintTools.find_node_types(event_graph, 'BOnlyFunc')
906 Вызывает self.assertGreater(len(matching), 0, 'BOnlyFunc not visible in event graph context')
907 Записывает в type_id значение matching[0]
909 В контексте — with self.assertToolRaisesRuntimeError()
910   Вызывает BlueprintTools.create_node( event_graph, type_id, unreal.IntPoint(0, 0), declaring_class=self.blueprint.generated_class())
```

<a id="sym-2109723"></a>

## test_create_node_declaring_class_delegate

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 914 · function

```
test_create_node_declaring_class_delegate(self)
```

AST · строки 914–926

```
915 Операция — """declaring_class picks the correct delegate Call node when siblings share the same dispatcher."""
916 Записывает в self.sibling_blueprint значение BlueprintTools.create(self.test_folder, 'SiblingBP', unreal.Actor.static_class())
917 Вызывает BlueprintTools.add_event_dispatcher(self.blueprint, 'SharedDelegate')
918 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
919 Вызывает BlueprintTools.add_event_dispatcher(self.sibling_blueprint, 'SharedDelegate')
920 Вызывает BlueprintTools.compile_blueprint(self.sibling_blueprint)
921 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
922 Записывает в node значение BlueprintTools.create_node( event_graph, 'Default|CallSharedDelegate', unreal.IntPoint(0, 0), declaring_class=self.blueprint.generated_class())
925 Вызывает self.assertIsInstance(node, unreal.EdGraphNode)
926 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
```

<a id="sym-2109724"></a>

## test_retarget_node_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 928 · function

```
test_retarget_node_class(self)
```

AST · строки 928–937

```
929 Операция — """retarget_node_class updates a supported node's class reference in place."""
930 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
931 Записывает в cast_types значение BlueprintTools.find_node_types(event_graph, 'CastToActor')
932 Вызывает self.assertGreater(len(cast_types), 0, 'No CastToActor node type found')
933 Записывает в cast_node значение BlueprintTools.create_node( event_graph, cast_types[0], unreal.IntPoint(0, 0))
935 Вызывает BlueprintTools.retarget_node_class( cast_node, unreal.Actor.static_class(), unreal.Pawn.static_class())
937 Вызывает self.assertIn('Pawn', BlueprintTools._get_node_info(cast_node).type_id)
```

<a id="sym-2109725"></a>

## test_retarget_node_class_unsupported_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 939 · function

```
test_retarget_node_class_unsupported_raises(self)
```

AST · строки 939–946

```
940 Операция — """retarget_node_class raises for node types that don't carry a class reference."""
941 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
942 Записывает в macro_node значение BlueprintTools.create_node( event_graph, 'Utilities|FlowControl|ForLoop', unreal.IntPoint(0, 0))
944 В контексте — with self.assertToolRaisesRuntimeError()
945   Вызывает BlueprintTools.retarget_node_class( macro_node, unreal.Actor.static_class(), unreal.Pawn.static_class())
```

<a id="sym-2109726"></a>

## test_retarget_node_class_wrong_old_class_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 948 · function

```
test_retarget_node_class_wrong_old_class_raises(self)
```

AST · строки 948–957

```
949 Операция — """retarget_node_class raises when old_class doesn't match the node's current class."""
950 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
951 Записывает в cast_types значение BlueprintTools.find_node_types(event_graph, 'CastToActor')
952 Вызывает self.assertGreater(len(cast_types), 0, 'No CastToActor node type found')
953 Записывает в cast_node значение BlueprintTools.create_node( event_graph, cast_types[0], unreal.IntPoint(0, 0))
955 В контексте — with self.assertToolRaisesRuntimeError()
956   Вызывает BlueprintTools.retarget_node_class( cast_node, unreal.Pawn.static_class(), unreal.Character.static_class())
```

<a id="sym-2109727"></a>

## _make_connected_create_event_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 959 · function

```
_make_connected_create_event_node(self, event_graph)
```

AST · строки 959–972

```
960 Операция — """Helper: returns (create_event_node, set_timer_node) with OutputDelegate connected."""
961 Записывает в create_event_node значение BlueprintTools.create_node( event_graph, 'EventDispatchers|CreateEvent', unreal.IntPoint(0, 0))
963 Записывает в set_timer_node значение BlueprintTools.create_node( event_graph, 'Utilities|Time|SetTimerbyEvent', unreal.IntPoint(300, 0))
965 Записывает в output_delegate_pin значение next( p for p in BlueprintTools._get_node_info(create_event_node).output_pins if p.name == 'OutputDelegate')
968 Записывает в delegate_input_pin значение next( p for p in BlueprintTools._get_node_info(set_timer_node).input_pins if p.name == 'Delegate')
971 Вызывает BlueprintTools.connect_pins(output_delegate_pin.pin_id, delegate_input_pin.pin_id)
972 Возвращает create_event_node, set_timer_node
```

<a id="sym-2109728"></a>

## test_create_event_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 974 · function

```
test_create_event_node(self)
```

AST · строки 974–987

```
975 Операция — """Ensures Create Event nodes can be connected, listed, bound, and compiled."""
976 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
977 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
978 Записывает в create_event_node, _ значение self._make_connected_create_event_node(event_graph)
980 Записывает в compatible значение BlueprintTools.list_compatible_event_functions(create_event_node)
981 Вызывает self.assertIn('TearOff', compatible)
983 Вызывает self.assertEqual(BlueprintTools.get_create_event_function(create_event_node), '')
984 Вызывает BlueprintTools.set_create_event_function(create_event_node, 'TearOff')
985 Вызывает self.assertEqual(BlueprintTools.get_create_event_function(create_event_node), 'TearOff')
987 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
```

<a id="sym-2109729"></a>

## test_create_event_node_list_and_set_raise_when_unconnected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 989 · function

```
test_create_event_node_list_and_set_raise_when_unconnected(self)
```

AST · строки 989–997

```
990 Операция — """Ensures Create Event tools raise when OutputDelegate is not connected."""
991 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
992 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
993 Записывает в create_event_node значение BlueprintTools.create_node( event_graph, 'EventDispatchers|CreateEvent', unreal.IntPoint(0, 0))
996 В контексте — with self.assertToolRaisesRuntimeError()
997   Вызывает BlueprintTools.list_compatible_event_functions(create_event_node)
```

<a id="sym-2109730"></a>

## test_create_event_node_invalid_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 999 · function

```
test_create_event_node_invalid_raises(self)
```

AST · строки 999–1006

```
1000 Операция — """Ensures set_create_event_function raises for an incompatible function name."""
1001 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
1002 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1003 Записывает в create_event_node, _ значение self._make_connected_create_event_node(event_graph)
1005 В контексте — with self.assertToolRaisesRuntimeError()
1006   Вызывает BlueprintTools.set_create_event_function(create_event_node, 'NotAFunction')
```

<a id="sym-2109731"></a>

## test_find_nodes_by_title

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1008 · function

```
test_find_nodes_by_title(self)
```

AST · строки 1008–1015

```
1009 Операция — """Ensures find_nodes returns nodes whose title contains the given substring."""
1010 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1011 Вызывает BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(0, 0))
1012 Записывает в results значение BlueprintTools.find_nodes(graph, title='print')
1013 Записывает в titles значение [n.get_node_title().lower() for n in results]
1014 Вызывает self.assertTrue(all('print' in t for t in titles))
1015 Вызывает self.assertGreater(len(results), 0)
```

<a id="sym-2109732"></a>

## test_find_nodes_by_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1017 · function

```
test_find_nodes_by_class(self)
```

AST · строки 1017–1032

```
1018 Операция — """Ensures find_nodes returns only nodes of the given class and its subclasses."""
1019 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1020 Вызывает BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(0, 0))
1021 Записывает в results значение BlueprintTools.find_nodes(graph, node_class=unreal.K2Node_Event.static_class())
1022 Вызывает self.assertGreater(len(results), 0)
1023 Цикл — for node in results
1024   Вызывает self.assertIsInstance(node, unreal.K2Node_Event)
1026 Записывает в non_event_titles значение [ n.get_node_title() for n in BlueprintTools.find_nodes(graph) if not isinstance(n, unreal.K2Node_Event) ]
1030 Записывает в result_titles значение [n.get_node_title() for n in results]
1031 Цикл — for title in non_event_titles
1032   Вызывает self.assertNotIn(title, result_titles)
```

<a id="sym-2109733"></a>

## test_find_nodes_combined_filters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1034 · function

```
test_find_nodes_combined_filters(self)
```

AST · строки 1034–1043

```
1035 Операция — """Ensures find_nodes ANDs the title and class filters."""
1036 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1037 Записывает в event_nodes значение BlueprintTools.find_nodes(graph, node_class=unreal.K2Node_Event.static_class())
1038 Вызывает self.assertGreater(len(event_nodes), 1)
1039 Записывает в first_title значение event_nodes[0].get_node_title()
1040 Записывает в results значение BlueprintTools.find_nodes( graph, title=first_title, node_class=unreal.K2Node_Event.static_class())
1042 Вызывает self.assertEqual(len(results), 1)
1043 Вызывает self.assertEqual(results[0].get_node_title(), first_title)
```

<a id="sym-2109734"></a>

## test_find_nodes_no_match

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1045 · function

```
test_find_nodes_no_match(self)
```

AST · строки 1045–1049

```
1046 Операция — """Ensures find_nodes returns an empty list when nothing matches."""
1047 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1048 Записывает в results значение BlueprintTools.find_nodes(graph, title='zzznomatch')
1049 Вызывает self.assertEqual(results, [])
```

<a id="sym-2109735"></a>

## test_find_nodes_entry_points_event_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1051 · function

```
test_find_nodes_entry_points_event_graph(self)
```

AST · строки 1051–1058

```
1052 Операция — """Ensures find_nodes with entry_points_only returns only event nodes in the event graph."""
1053 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1054 Вызывает BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(0, 0))
1055 Записывает в results значение BlueprintTools.find_nodes(graph, entry_points_only=True)
1056 Вызывает self.assertGreater(len(results), 0)
1057 Цикл — for node in results
1058   Вызывает self.assertIsInstance(node, unreal.K2Node_Event)
```

<a id="sym-2109736"></a>

## test_find_nodes_entry_points_function_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1060 · function

```
test_find_nodes_entry_points_function_graph(self)
```

AST · строки 1060–1065

```
1061 Операция — """Ensures find_nodes with entry_points_only returns the single function entry node."""
1062 Записывает в func_graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
1063 Записывает в results значение BlueprintTools.find_nodes(func_graph, entry_points_only=True)
1064 Вызывает self.assertEqual(len(results), 1)
1065 Вызывает self.assertIsInstance(results[0], unreal.K2Node_FunctionEntry)
```

<a id="sym-2109737"></a>

## test_get_connected_subgraph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1067 · function

```
test_get_connected_subgraph(self)
```

AST · строки 1067–1088

```
1068 Операция — """Ensures get_connected_subgraph returns only nodes reachable from the given node."""
1069 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1070 Записывает в event_nodes значение BlueprintTools.find_nodes(graph, node_class=unreal.K2Node_Event.static_class())
1071 Вызывает self.assertGreaterEqual(len(event_nodes), 2)
1072 Записывает в first_event значение event_nodes[0]
1073 Записывает в second_event значение event_nodes[1]
1075 Записывает в print_node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(300, 0))
1076 Записывает в exec_out значение BlueprintTools._get_node_info(first_event).output_pins[1].pin_id
1077 Записывает в exec_in значение BlueprintTools._get_node_info(print_node).input_pins[0].pin_id
1078 Вызывает BlueprintTools.connect_pins(exec_out, exec_in)
1080 Записывает в first_subgraph значение BlueprintTools.get_connected_subgraph(first_event)
1081 Записывает в first_nodes значение [info.node for info in first_subgraph]
1082 Вызывает self.assertIn(first_event, first_nodes)
1083 Вызывает self.assertIn(print_node, first_nodes)
1085 Записывает в second_subgraph значение BlueprintTools.get_connected_subgraph(second_event)
1086 Записывает в second_nodes значение [info.node for info in second_subgraph]
1087 Вызывает self.assertIn(second_event, second_nodes)
1088 Вызывает self.assertNotIn(print_node, second_nodes)
```

<a id="sym-2109738"></a>

## test_get_connected_subgraph_isolated_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1090 · function

```
test_get_connected_subgraph_isolated_node(self)
```

AST · строки 1090–1096

```
1091 Операция — """Ensures get_connected_subgraph on an unconnected node returns only that node."""
1092 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1093 Записывает в node значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(0, 0))
1094 Записывает в result значение BlueprintTools.get_connected_subgraph(node)
1095 Вызывает self.assertEqual(len(result), 1)
1096 Вызывает self.assertEqual(result[0].node, node)
```

<a id="sym-2109739"></a>

## test_add_array_member_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1098 · function

```
test_add_array_member_variable(self)
```

AST · строки 1098–1103

```
1099 Операция — """Ensures add_variable with container_type=ARRAY creates an array-typed member variable."""
1100 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyIntArray', 'int', container_type=ContainerType.ARRAY)
1101 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
1102 Записывает в cdo значение unreal.get_default_object(self.blueprint.generated_class())
1103 Вызывает self.assertIsInstance(cdo.get_editor_property('MyIntArray'), unreal.Array)
```

<a id="sym-2109740"></a>

## test_add_array_struct_member_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1105 · function

```
test_add_array_struct_member_variable(self)
```

AST · строки 1105–1111

```
1106 Операция — """Ensures add_struct_variable with container_type=ARRAY creates an array of struct."""
1107 Вызывает BlueprintTools.add_struct_variable( self.blueprint, 'MyHitArray', unreal.HitResult.static_struct(), container_type=ContainerType.ARRAY)
1109 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
1110 Записывает в cdo значение unreal.get_default_object(self.blueprint.generated_class())
1111 Вызывает self.assertIsInstance(cdo.get_editor_property('MyHitArray'), unreal.Array)
```

<a id="sym-2109741"></a>

## test_add_array_object_member_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1113 · function

```
test_add_array_object_member_variable(self)
```

AST · строки 1113–1119

```
1114 Операция — """Ensures add_object_variable with container_type=ARRAY creates an array of object references."""
1115 Вызывает BlueprintTools.add_object_variable( self.blueprint, 'MyActorArray', unreal.Actor.static_class(), container_type=ContainerType.ARRAY)
1117 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
1118 Записывает в cdo значение unreal.get_default_object(self.blueprint.generated_class())
1119 Вызывает self.assertIsInstance(cdo.get_editor_property('MyActorArray'), unreal.Array)
```

<a id="sym-2109742"></a>

## test_add_array_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1121 · function

```
test_add_array_function_param(self)
```

AST · строки 1121–1130

```
1122 Операция — """Ensures add_function_param with container_type=ARRAY creates an array input parameter."""
1123 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
1124 Записывает в pin значение BlueprintTools.add_function_param(graph, 'MyIntArray', 'int', True, container_type=ContainerType.ARRAY)
1125 Вызывает self.assertIsNotNone(pin)
1126 Записывает в node_info значение BlueprintTools._get_node_info(BlueprintTools.find_nodes(graph)[0])
1127 Записывает в pin_names значение [p.name for p in node_info.output_pins]
1128 Вызывает self.assertIn('MyIntArray', pin_names)
1129 Записывает в type_id значение next(p.type_id for p in node_info.output_pins if p.name == 'MyIntArray')
1130 Вызывает self.assertIn('Array', type_id)
```

<a id="sym-2109743"></a>

## test_add_array_struct_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1132 · function

```
test_add_array_struct_function_param(self)
```

AST · строки 1132–1142

```
1133 Операция — """Ensures add_struct_function_param with container_type=ARRAY creates an array of struct params."""
1134 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
1135 Записывает в pin значение BlueprintTools.add_struct_function_param( graph, 'MyHitArray', unreal.HitResult.static_struct(), True, container_type=ContainerType.ARRAY)
1137 Вызывает self.assertIsNotNone(pin)
1138 Записывает в node_info значение BlueprintTools._get_node_info(BlueprintTools.find_nodes(graph)[0])
1139 Записывает в pin_names значение [p.name for p in node_info.output_pins]
1140 Вызывает self.assertIn('MyHitArray', pin_names)
1141 Записывает в type_id значение next(p.type_id for p in node_info.output_pins if p.name == 'MyHitArray')
1142 Вызывает self.assertIn('Array', type_id)
```

<a id="sym-2109744"></a>

## test_add_array_object_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1144 · function

```
test_add_array_object_function_param(self)
```

AST · строки 1144–1154

```
1145 Операция — """Ensures add_object_function_param with container_type=ARRAY creates an array of object ref params."""
1146 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
1147 Записывает в pin значение BlueprintTools.add_object_function_param( graph, 'MyActorArray', unreal.Actor.static_class(), True, container_type=ContainerType.ARRAY)
1149 Вызывает self.assertIsNotNone(pin)
1150 Записывает в node_info значение BlueprintTools._get_node_info(BlueprintTools.find_nodes(graph)[0])
1151 Записывает в pin_names значение [p.name for p in node_info.output_pins]
1152 Вызывает self.assertIn('MyActorArray', pin_names)
1153 Записывает в type_id значение next(p.type_id for p in node_info.output_pins if p.name == 'MyActorArray')
1154 Вызывает self.assertIn('Array', type_id)
```

<a id="sym-2109745"></a>

## test_add_set_member_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1156 · function

```
test_add_set_member_variable(self)
```

AST · строки 1156–1161

```
1157 Операция — """Ensures add_variable with container_type=SET creates a set-typed member variable."""
1158 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyIntSet', 'int', container_type=ContainerType.SET)
1159 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
1160 Записывает в cdo значение unreal.get_default_object(self.blueprint.generated_class())
1161 Вызывает self.assertIsInstance(cdo.get_editor_property('MyIntSet'), unreal.Set)
```

<a id="sym-2109746"></a>

## test_add_map_member_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1163 · function

```
test_add_map_member_variable(self)
```

AST · строки 1163–1168

```
1164 Операция — """Ensures add_variable with container_type=MAP creates a string-keyed map variable."""
1165 Вызывает BlueprintTools.add_variable(self.blueprint, 'MyIntMap', 'int', container_type=ContainerType.MAP)
1166 Вызывает BlueprintTools.compile_blueprint(self.blueprint)
1167 Записывает в cdo значение unreal.get_default_object(self.blueprint.generated_class())
1168 Вызывает self.assertIsInstance(cdo.get_editor_property('MyIntMap'), unreal.Map)
```

<a id="sym-2109747"></a>

## test_add_set_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1170 · function

```
test_add_set_function_param(self)
```

AST · строки 1170–1177

```
1171 Операция — """Ensures add_function_param with container_type=SET creates a set input parameter."""
1172 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
1173 Записывает в pin значение BlueprintTools.add_function_param(graph, 'MyIntSet', 'int', True, container_type=ContainerType.SET)
1174 Вызывает self.assertIsNotNone(pin)
1175 Записывает в node_info значение BlueprintTools._get_node_info(BlueprintTools.find_nodes(graph)[0])
1176 Записывает в type_id значение next(p.type_id for p in node_info.output_pins if p.name == 'MyIntSet')
1177 Вызывает self.assertIn('Set', type_id)
```

<a id="sym-2109748"></a>

## test_add_map_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1179 · function

```
test_add_map_function_param(self)
```

AST · строки 1179–1186

```
1180 Операция — """Ensures add_function_param with container_type=MAP creates a map input parameter."""
1181 Записывает в graph значение BlueprintTools.add_function_graph(self.blueprint, 'MyFunction')
1182 Записывает в pin значение BlueprintTools.add_function_param(graph, 'MyIntMap', 'int', True, container_type=ContainerType.MAP)
1183 Вызывает self.assertIsNotNone(pin)
1184 Записывает в node_info значение BlueprintTools._get_node_info(BlueprintTools.find_nodes(graph)[0])
1185 Записывает в type_id значение next(p.type_id for p in node_info.output_pins if p.name == 'MyIntMap')
1186 Вызывает self.assertIn('Map', type_id)
```

<a id="sym-2109749"></a>

## test_find_assets_blueprint_class_filter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1188 · function

```
test_find_assets_blueprint_class_filter(self)
```

AST · строки 1188–1197

```
1189 Операция — """Ensures find_assets returns Blueprint assets when filtering by the generated class.

    asset_data.get_class() returns UBlueprint for all Blueprint assets rather than
    the Blueprint's generated class, so find_assets must use ObjectTools.get_class()
    to resolve the generated class before applying the type filter.
    """
1195 Записывает в blueprint_path значение f'{self.test_folder}TestBlueprint'
1196 Записывает в results значение AssetTools.find_assets(self.test_folder, asset_type=unreal.Actor.static_class())
1197 Вызывает self.assertIn(blueprint_path, results)
```

<a id="sym-2109750"></a>

## test_arrange_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1199 · function

```
test_arrange_nodes(self)
```

AST · строки 1199–1222

```
1200 Операция — """Ensures arrange_nodes separates overlapping nodes by at least ROW_PADDING vertically
    and COL_PADDING horizontally when connected."""
1202 Записывает в event_graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1203 Записывает в origin значение unreal.IntPoint(0, 0)
1204 Записывает в node_a значение BlueprintTools.create_node(event_graph, 'Development|PrintString', origin)
1205 Записывает в node_b значение BlueprintTools.create_node(event_graph, 'Development|PrintString', origin)
1206 Записывает в node_c значение BlueprintTools.create_node(event_graph, 'Development|PrintString', origin)
1207 Вызывает BlueprintTools.connect_pins( BlueprintTools._get_node_info(node_a).output_pins[0].pin_id, BlueprintTools._get_node_info(node_b).input_pins[0].pin_id, )
1211 Записывает в all_nodes значение BlueprintTools.find_nodes(event_graph)
1212 Цикл — for node in all_nodes
1213   Вызывает BlueprintTools.set_node_position(node, origin)
1214 Вызывает BlueprintTools.arrange_nodes(all_nodes)
1215 Цикл — for i, node_i in enumerate(all_nodes)
1216   Цикл — for node_j in all_nodes[i + 1:]
1217     Записывает в pos_i значение BlueprintTools._get_node_info(node_i).position
1218     Записывает в pos_j значение BlueprintTools._get_node_info(node_j).position
1219     Вызывает self.assertTrue( abs(pos_i.x - pos_j.x) >= GraphFormatter.COL_PADDING or abs(pos_i.y - pos_j.y) >= GraphFormatter.ROW_PADDING )
```

<a id="sym-2109751"></a>

## test_get_node_type_pins_valid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1224 · function

```
test_get_node_type_pins_valid(self)
```

AST · строки 1224–1231

```
1225 Операция — """get_node_type_pins returns pin info for a known node type."""
1226 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1227 Записывает в info значение BlueprintTools.get_node_type_pins(graph, 'Development|PrintString')
1228 Записывает в input_names значение [p.name for p in info.input_pins]
1229 Записывает в output_names значение [p.name for p in info.output_pins]
1230 Вызывает self.assertIn('InString', input_names)
1231 Вызывает self.assertIn('then', output_names)
```

<a id="sym-2109752"></a>

## test_get_node_type_pins_invalid_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1233 · function

```
test_get_node_type_pins_invalid_raises(self)
```

AST · строки 1233–1237

```
1234 Операция — """get_node_type_pins raises for an unknown node type."""
1235 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1236 В контексте — with self.assertToolRaisesRuntimeError()
1237   Вызывает BlueprintTools.get_node_type_pins(graph, 'NoSuchNode|Invalid')
```

<a id="sym-2109753"></a>

## test_add_and_remove_node_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1239 · function

```
test_add_and_remove_node_pin(self)
```

AST · строки 1239–1253

```
1240 Операция — """add_node_pin returns the new pin's PinID; remove_node_pin removes it."""
1241 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1242 Записывает в node значение BlueprintTools.create_node( graph, 'Utilities|FlowControl|Sequence', unreal.IntPoint(0, 0))
1244 Записывает в pins_before значение BlueprintTools._get_node_info(node).output_pins
1245 Записывает в new_pin_id значение BlueprintTools.add_node_pin(node)
1246 Записывает в pins_after значение BlueprintTools._get_node_info(node).output_pins
1247 Вызывает self.assertEqual(len(pins_after), len(pins_before) + 1)
1248 Записывает в new_pin_name значение next(p.name for p in pins_after if p.name not in {p.name for p in pins_before})
1249 Вызывает self.assertEqual(new_pin_id.index_id, next(i for i, p in enumerate(pins_after) if p.name == new_pin_name))
1250 Вызывает BlueprintTools.remove_node_pin(node, new_pin_id)
1251 Записывает в pins_final значение BlueprintTools._get_node_info(node).output_pins
1252 Вызывает self.assertEqual(len(pins_final), len(pins_before))
1253 Вызывает self.assertNotIn(new_pin_name, {p.name for p in pins_final})
```

<a id="sym-2109754"></a>

## test_write_graph_dsl_creates_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1255 · function

```
test_write_graph_dsl_creates_nodes(self)
```

AST · строки 1255–1261

```
1256 Операция — """write_graph_dsl adds nodes to the event graph from DSL code."""
1257 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1258 Вызывает BlueprintTools.write_graph_dsl(graph, '(event Custom|MyEvent\n  (Development|PrintString "Hello"))')
1259 Записывает в type_ids значение [BlueprintTools._get_node_info(n).type_id for n in BlueprintTools.find_nodes(graph)]
1260 Вызывает self.assertIn('AddEvent|Custom|MyEvent', type_ids)
1261 Вызывает self.assertIn('Development|PrintString', type_ids)
```

<a id="sym-2109755"></a>

## test_write_graph_dsl_replaces_stale_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1263 · function

```
test_write_graph_dsl_replaces_stale_nodes(self)
```

AST · строки 1263–1270

```
1264 Операция — """write_graph_dsl removes old nodes when an event is rewritten."""
1265 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1266 Вызывает BlueprintTools.write_graph_dsl(graph, '(event Custom|MyEvent\n  (Development|PrintString "Hello"))')
1267 Вызывает BlueprintTools.write_graph_dsl(graph, '(event Custom|MyEvent\n  (Utilities|FlowControl|ForLoop 0 1))')
1268 Записывает в type_ids значение [BlueprintTools._get_node_info(n).type_id for n in BlueprintTools.find_nodes(graph)]
1269 Вызывает self.assertNotIn('Development|PrintString', type_ids)
1270 Вызывает self.assertIn('Utilities|FlowControl|ForLoop', type_ids)
```

<a id="sym-2109756"></a>

## test_write_graph_dsl_invalid_code_raises_and_restores

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1272 · function

```
test_write_graph_dsl_invalid_code_raises_and_restores(self)
```

AST · строки 1272–1280

```
1273 Операция — """write_graph_dsl raises on invalid code and leaves the graph unchanged."""
1274 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1275 Вызывает BlueprintTools.write_graph_dsl(graph, '(event Custom|MyEvent\n  (Development|PrintString "Hello"))')
1276 Записывает в nodes_before значение {n.get_path_name() for n in BlueprintTools.find_nodes(graph)}
1277 В контексте — with self.assertToolRaisesRuntimeError()
1278   Вызывает BlueprintTools.write_graph_dsl(graph, '(event Custom|MyEvent\n  (NoSuchNode|Invalid))')
1279 Записывает в nodes_after значение {n.get_path_name() for n in BlueprintTools.find_nodes(graph)}
1280 Вызывает self.assertEqual(nodes_before, nodes_after)
```

<a id="sym-2109757"></a>

## test_write_graph_dsl_orphaned_nodes_raise

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1282 · function

```
test_write_graph_dsl_orphaned_nodes_raise(self)
```

AST · строки 1282–1289

```
1283 Операция — """write_graph_dsl silently removes pre-existing orphaned nodes."""
1284 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1285 Записывает в orphan значение BlueprintTools.create_node(graph, 'Development|PrintString', unreal.IntPoint(0, 0))
1286 Записывает в orphan_path значение orphan.get_path_name()
1287 Вызывает BlueprintTools.write_graph_dsl(graph, '(event Custom|MyEvent\n  (Development|PrintString "Hello"))')
1288 Записывает в remaining значение {n.get_path_name() for n in BlueprintTools.find_nodes(graph)}
1289 Вызывает self.assertNotIn(orphan_path, remaining)
```

<a id="sym-2109758"></a>

## test_read_graph_dsl_returns_code

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1291 · function

```
test_read_graph_dsl_returns_code(self)
```

AST · строки 1291–1297

```
1292 Операция — """read_graph_dsl returns DSL code representing the written events and nodes."""
1293 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1294 Вызывает BlueprintTools.write_graph_dsl(graph, '(event Custom|MyEvent\n  (Development|PrintString "Hello"))')
1295 Записывает в code значение BlueprintTools.read_graph_dsl(graph)
1296 Вызывает self.assertIn('Custom|MyEvent', code)
1297 Вызывает self.assertIn('Development|PrintString', code)
```

<a id="sym-2109759"></a>

## test_write_graph_dsl_regular_event_creates_override

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1299 · function

```
test_write_graph_dsl_regular_event_creates_override(self)
```

AST · строки 1299–1305

```
1300 Операция — """write_graph_dsl with a built-in event name creates a K2Node_Event override."""
1301 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1302 Вызывает BlueprintTools.write_graph_dsl(graph, '(event EventBeginPlay\n  (Development|PrintString "Init"))')
1303 Записывает в nodes значение BlueprintTools.find_nodes(graph)
1304 Записывает в event_nodes значение [n for n in nodes if isinstance(n, unreal.K2Node_Event)]
1305 Вызывает self.assertTrue(any('BeginPlay' in n.get_node_title() for n in event_nodes))
```

<a id="sym-2109760"></a>

## test_read_graph_dsl_round_trips_regular_event

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1307 · function

```
test_read_graph_dsl_round_trips_regular_event(self)
```

AST · строки 1307–1313

```
1308 Операция — """read_graph_dsl preserves the event name for a built-in event override."""
1309 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1310 Вызывает BlueprintTools.write_graph_dsl(graph, '(event EventBeginPlay\n  (Development|PrintString "Init"))')
1311 Записывает в code значение BlueprintTools.read_graph_dsl(graph)
1312 Вызывает self.assertIn('EventBeginPlay', code)
1313 Вызывает self.assertNotIn('Custom|', code)
```

<a id="sym-2109761"></a>

## test_write_read_dsl_comprehensive

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint.py, строка 1315 · function

```
test_write_read_dsl_comprehensive(self)
```

AST · строки 1315–1376

```
1316 Операция — """write_graph_dsl + read_graph_dsl exercises the major DSL features:
    if (then-only), for range, and bind+exec-cont (cast).

    Uses bind+exec-cont form on the cast to exercise the new feature.
    The decompiler emits a canonical form (without the explicit bind name),
    which is verified by exact structural assertions and an idempotency
    check: re-writing the decompiled output must produce identical output.
    """
1324 Записывает в graph значение BlueprintTools.get_graph(self.blueprint, 'EventGraph')
1326 Записывает в cast_types значение BlueprintTools.find_node_types(graph, 'CastToActor')
1327 Вызывает self.assertGreater(len(cast_types), 0, 'No CastToActor node type found')
1328 Записывает в cast_type значение cast_types[0]
1333 Записывает в dsl значение ( '(event Custom|TestDSL\n' '  (if (== 1 1)\n' '    (for _ (range 3)\n' '      (Development|PrintString "loop")))\n' f'  (bind actor ({cast_type} self)\n' '    (:then\n' '      (Development|PrintString actor))\n' '    (:CastFailed\n' '      (Development|PrintString "cast failed"))))' )
1345 Вызывает BlueprintTools.write_graph_dsl(graph, dsl)
1346 Записывает в code значение BlueprintTools.read_graph_dsl(graph)
1349 Записывает в test_block значение next( (b.strip() for b in code.split('\n\n') if 'Custom|TestDSL' in b), None)
1351 Вызывает self.assertIsNotNone(test_block, 'Custom|TestDSL event not found in decompiled output')
1358 Записывает в expected значение ( '(event Custom|TestDSL\n' '  (if (== 1 1)\n' '    (for _ (range 3)\n' '      (Development|PrintString "loop")))\n' f'  (bind _asactor ({cast_type} self)\n' '    (:then\n' '      (Development|PrintString (Utilities|GetDisplayName _asactor)))\n' '    (:CastFailed\n' '      (Development|PrintString "cast failed"))))' )
1369 Вызывает self.assertEqual(test_block, expected)
1372 Вызывает BlueprintTools.write_graph_dsl(graph, test_block)
1373 Записывает в code2 значение BlueprintTools.read_graph_dsl(graph)
1374 Записывает в test_block2 значение next( (b.strip() for b in code2.split('\n\n') if 'Custom|TestDSL' in b), None)
1376 Вызывает self.assertEqual(test_block, test_block2)
```

<a id="sym-2109762"></a>

## __repr__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 45 · function

```
str __repr__(self)
```

AST · строки 45–47

```
46 Записывает в type_id значение getattr(self.node, 'type_id', '?')
47 Возвращает f'<{type_id}:{self.direction or "pin"}#{self.index_id}>'
```

<a id="sym-2109763"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 60 · function

```
__init__(self, type_id: str)
```

AST · строки 60–62

```
61 Записывает в self.type_id значение type_id
62 Обновляет self._info операцией : '_FakeNodeInfo' = с _make_node_info(type_id)
```

<a id="sym-2109764"></a>

## _make_node_info

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 65 · function

```
_FakeNodeInfo _make_node_info(type_id: str)
```

AST · строки 65–274

```
66 Операция — """Return a _FakeNodeInfo with appropriate pins for *type_id*."""
67 Если type_id == 'Utilities|FlowControl|Branch'
68   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Condition', 'bool')], output_pins=[_FakePin('then', _EXEC_TYPE), _FakePin('else', _EXEC_TYPE)], )
73 Если type_id == 'Utilities|FlowControl|WhileLoop'
74   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Condition', 'bool')], output_pins=[_FakePin('LoopBody', _EXEC_TYPE), _FakePin('Completed', _EXEC_TYPE)], )
79 Если type_id.startswith('AddEvent|')
80   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[], output_pins=[_FakePin('then', _EXEC_TYPE)], )
85 Если type_id == 'Math|Vector|MakeVector'
86   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('X', 'float'), _FakePin('Y', 'float'), _FakePin('Z', 'float')], output_pins=[_FakePin('ReturnValue', 'Vector')], )
91 Если type_id == 'Math|Vector|BreakVector'
92   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('InVec', 'Vector')], output_pins=[_FakePin('X', 'float'), _FakePin('Y', 'float'), _FakePin('Z', 'float')], )
97 Если type_id == 'Math|Rotator|MakeRotator'
98   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('Pitch', 'float'), _FakePin('Yaw', 'float'), _FakePin('Roll', 'float')], output_pins=[_FakePin('ReturnValue', 'Rotator')], )
103 Если type_id == 'Math|Rotator|BreakRotator'
104   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('InRot', 'Rotator')], output_pins=[_FakePin('Pitch', 'float'), _FakePin('Yaw', 'float'), _FakePin('Roll', 'float')], )
109 Если type_id == 'Math|Transform|MakeTransform'
110   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('Location', 'Vector'), _FakePin('Rotation', 'Rotator'), _FakePin('Scale', 'Vector')], output_pins=[_FakePin('ReturnValue', 'Transform')], )
116 Если type_id == 'Math|Transform|BreakTransform'
117   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('InTransform', 'Transform')], output_pins=[_FakePin('Location', 'Vector'), _FakePin('Rotation', 'Rotator'), _FakePin('Scale', 'Vector')], )
123 Если type_id in ('Utilities|FlowControl|ForEachLoop', 'Utilities|Array|ForEachLoop')
124   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Array', 'array')], output_pins=[ _FakePin('LoopBody', _EXEC_TYPE), _FakePin('Array Element', 'wildcard'), _FakePin('Array Index', 'int'), _FakePin('Completed', _EXEC_TYPE), ], )
134 Если type_id in ('Utilities|FlowControl|ForEachLoopWithBreak', 'Utilities|Array|ForEachLoopWithBreak')
136   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[ _FakePin('execute', _EXEC_TYPE), _FakePin('Break', _EXEC_TYPE), _FakePin('Array', 'array'), ], output_pins=[ _FakePin('LoopBody', _EXEC_TYPE), _FakePin('Array Element', 'wildcard'), _FakePin('Array Index', 'int'), _FakePin('Completed', _EXEC_TYPE), ], )
150 Если type_id == 'Utilities|FlowControl|ForLoop'
151   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[ _FakePin('execute', _EXEC_TYPE), _FakePin('FirstIndex', 'int'), _FakePin('LastIndex', 'int'), ], output_pins=[ _FakePin('LoopBody', _EXEC_TYPE), _FakePin('Index', 'int'), _FakePin('Completed', _EXEC_TYPE), ], )
164 Если type_id == 'Utilities|FlowControl|ForLoopWithBreak'
165   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[ _FakePin('execute', _EXEC_TYPE), _FakePin('Break', _EXEC_TYPE), _FakePin('FirstIndex', 'int'), _FakePin('LastIndex', 'int'), ], output_pins=[ _FakePin('LoopBody', _EXEC_TYPE), _FakePin('Index', 'int'), _FakePin('Completed', _EXEC_TYPE), ], )
179 Если type_id == 'Utilities|FlowControl|MultiGate'
180   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE)], output_pins=[_FakePin('Out 0', _EXEC_TYPE), _FakePin('Out 1', _EXEC_TYPE)], )
185 Если type_id in ('Utilities|FlowControl|Select', 'Utilities|Select')
186   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[ _FakePin('A', 'wildcard'), _FakePin('B', 'wildcard'), _FakePin('Condition', 'bool'), ], output_pins=[_FakePin('ReturnValue', 'wildcard')], )
195 Если type_id.startswith('Utilities|Operators|')
196   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('A', 'wildcard'), _FakePin('B', 'wildcard')], output_pins=[_FakePin('Result', 'wildcard')], )
201 Если type_id in ('Math|Boolean|ANDBoolean', 'Math|Boolean|ORBoolean', 'Math|Boolean|XORBoolean', 'Math|Boolean|NORBoolean')
203   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('A', 'bool'), _FakePin('B', 'bool')], output_pins=[_FakePin('Result', 'bool')], )
208 Если type_id == 'Math|Boolean|NOTBoolean'
209   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('Input', 'bool')], output_pins=[_FakePin('Result', 'bool')], )
214 Если type_id == '|ReturnNode'
215   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('ReturnValue', 'wildcard')], output_pins=[], )
220 Если type_id in ('Utilities|FlowControl|SwitchOnInt', 'Utilities|FlowControl|SwitchOnString', 'Utilities|FlowControl|Switch|SwitchonInt', 'Utilities|FlowControl|Switch|SwitchonString')
222   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Selection', 'wildcard')], output_pins=[ _FakePin('0', _EXEC_TYPE), _FakePin('1', _EXEC_TYPE), _FakePin('Default', _EXEC_TYPE), ], )
231 Если type_id == 'Variables|Getareferencetoself'
232   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[], output_pins=[_FakePin('self', 'Self Object Reference')], )
237 Если type_id == 'Utilities|IsValid'
238   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Object', 'object')], output_pins=[_FakePin('Is Valid', _EXEC_TYPE), _FakePin('Is Not Valid', _EXEC_TYPE)], )
243 Если type_id == 'Ability|Tasks|WaitDelay'
244   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Duration', 'float')], output_pins=[_FakePin('OnWait', _EXEC_TYPE), _FakePin('OnComplete', _EXEC_TYPE)], )
249 Если type_id == 'Ability|Tasks|PlayMontage'
250   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Montage', 'object')], output_pins=[ _FakePin('OnCompleted', _EXEC_TYPE), _FakePin('OnBlendOut', _EXEC_TYPE), _FakePin('OnInterrupted', _EXEC_TYPE), ], )
259 Если type_id == 'Utilities|Casting|CastToActor'
260   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('Object', 'object')], output_pins=[ _FakePin('then', _EXEC_TYPE), _FakePin('CastFailed', _EXEC_TYPE), _FakePin('AsActor', 'object'), ], )
270 Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('InString', 'string')], output_pins=[_FakePin('then', _EXEC_TYPE), _FakePin('ReturnValue', 'wildcard')], )
```

<a id="sym-2109765"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 284 · function

```
setUp(self)
```

AST · строки 284–288

```
285 Обновляет self._created операцией : list[str] = с []
286 Обновляет self._connected операцией : list[tuple] = с []
287 Обновляет self._pin_values операцией : list[tuple] = с []
288 Обновляет self._node_list операцией : list[_FakeNode] = с []
```

<a id="sym-2109766"></a>

## _create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 290 · function

```
_create(self, graph, type_id, pos)
```

AST · строки 290–301

```
291 Записывает в node значение _FakeNode(type_id)
294 Записывает в ni значение node._info
295 Цикл — for i, pin in enumerate(ni.input_pins)
296   Записывает в pin.pin_id значение _FakePinID(node=node, index_id=i, direction='input')
297 Цикл — for i, pin in enumerate(ni.output_pins)
298   Записывает в pin.pin_id значение _FakePinID(node=node, index_id=i, direction='output')
299 Вызывает self._created.append(type_id)
300 Вызывает self._node_list.append(node)
301 Возвращает node
```

<a id="sym-2109767"></a>

## _connect

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 303 · function

```
_connect(self, out_pin, in_pin)
```

AST · строки 303–304

```
304 Вызывает self._connected.append((out_pin, in_pin))
```

<a id="sym-2109768"></a>

## _run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 306 · function

```
None _run(self, code: str, existing_nodes=None)
```

AST · строки 306–315

```
307 Записывает в existing значение list(existing_nodes or [])
308 Вызывает blueprint_dsl.Transpiler( None, self._create, self._connect, lambda n: n._info, lambda pid, val: self._pin_values.append((pid, val)), lambda graph: existing, ).transpile(code)
```

<a id="sym-2109769"></a>

## _created_types

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 317 · function

```
list[str] _created_types(self)
```

AST · строки 317–318

```
318 Возвращает self._created
```

<a id="sym-2109770"></a>

## _nodes_of_type

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 324 · function

```
list[_FakeNode] _nodes_of_type(self, type_id: str)
```

AST · строки 324–326

```
325 Операция — """Return all created nodes of *type_id* in creation order."""
326 Возвращает [n for n in self._node_list if n.type_id == type_id]
```

<a id="sym-2109771"></a>

## _node_of_type

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 328 · function

```
_FakeNode _node_of_type(self, type_id: str)
```

AST · строки 328–333

```
329 Операция — """Return the single created node of *type_id*; fail if count != 1."""
330 Записывает в nodes значение self._nodes_of_type(type_id)
331 Вызывает self.assertEqual(len(nodes), 1, f'Expected exactly 1 {type_id!r} node, found {len(nodes)}')
333 Возвращает nodes[0]
```

<a id="sym-2109772"></a>

## _data_out

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 339 · function

```
_FakePinID _data_out(self, node: _FakeNode, idx: int = 0)
```

AST · строки 339–342

```
340 Операция — """Return the *idx*-th non-exec output PinID of *node*."""
341 Записывает в data значение [p for p in node._info.output_pins if p.type_id != _EXEC_TYPE]
342 Возвращает data[idx].pin_id
```

<a id="sym-2109773"></a>

## _data_in

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 344 · function

```
_FakePinID _data_in(self, node: _FakeNode, idx: int = 0)
```

AST · строки 344–347

```
345 Операция — """Return the *idx*-th non-exec input PinID of *node*."""
346 Записывает в data значение [p for p in node._info.input_pins if p.type_id != _EXEC_TYPE]
347 Возвращает data[idx].pin_id
```

<a id="sym-2109774"></a>

## _named_out

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 349 · function

```
_FakePinID _named_out(self, node: _FakeNode, name: str)
```

AST · строки 349–353

```
350 Операция — """Return the output PinID of the pin named *name* on *node*."""
351 Записывает в pin значение next((p for p in node._info.output_pins if p.name == name), None)
352 Вызывает self.assertIsNotNone(pin, f'No output pin {name!r} on {node.type_id!r}')
353 Возвращает pin.pin_id
```

<a id="sym-2109775"></a>

## _named_in

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 355 · function

```
_FakePinID _named_in(self, node: _FakeNode, name: str)
```

AST · строки 355–359

```
356 Операция — """Return the input PinID of the pin named *name* on *node*."""
357 Записывает в pin значение next((p for p in node._info.input_pins if p.name == name), None)
358 Вызывает self.assertIsNotNone(pin, f'No input pin {name!r} on {node.type_id!r}')
359 Возвращает pin.pin_id
```

<a id="sym-2109776"></a>

## assertConnected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 365 · function

```
None assertConnected(self, out_pin: _FakePinID, in_pin: _FakePinID, msg: str = '')
```

AST · строки 365–369

```
366 Операция — """Assert that *out_pin* was wired to *in_pin* during transpilation."""
367 Вызывает self.assertIn( (out_pin, in_pin), self._connected, msg or f'Expected connection {out_pin!r} → {in_pin!r}')
```

<a id="sym-2109777"></a>

## assertCreatedBefore

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 371 · function

```
None assertCreatedBefore(self, first_type: str, second_type: str)
```

AST · строки 371–379

```
372 Операция — """Assert that the first *first_type* node was created before any *second_type* node."""
373 Записывает в types значение self._created_types()
374 Вызывает self.assertIn(first_type, types, f'{first_type!r} was never created')
375 Вызывает self.assertIn(second_type, types, f'{second_type!r} was never created')
376 Вызывает self.assertLess( types.index(first_type), types.index(second_type), f'Expected {first_type!r} created before {second_type!r}, ' f'but order was {types}')
```

<a id="sym-2109778"></a>

## test_parens

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 388 · function

```
test_parens(self)
```

AST · строки 388–390

```
389 Записывает в tokens значение tokenize('()')
390 Вызывает self.assertEqual(tokens, [Symbol('('), Symbol(')')])
```

<a id="sym-2109779"></a>

## test_integer

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 392 · function

```
test_integer(self)
```

AST · строки 392–394

```
393 Вызывает self.assertEqual(tokenize('42'), [42])
394 Вызывает self.assertIsInstance(tokenize('42')[0], int)
```

<a id="sym-2109780"></a>

## test_negative_integer

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 396 · function

```
test_negative_integer(self)
```

AST · строки 396–397

```
397 Вызывает self.assertEqual(tokenize('-3'), [-3])
```

<a id="sym-2109781"></a>

## test_float

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 399 · function

```
test_float(self)
```

AST · строки 399–400

```
400 Вызывает self.assertEqual(tokenize('3.14'), [3.14])
```

<a id="sym-2109782"></a>

## test_bool_true

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 402 · function

```
test_bool_true(self)
```

AST · строки 402–405

```
403 Вызывает self.assertEqual(tokenize('true'), [True])
404 Вызывает self.assertEqual(tokenize('True'), [True])
405 Вызывает self.assertEqual(tokenize('TRUE'), [True])
```

<a id="sym-2109783"></a>

## test_bool_false

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 407 · function

```
test_bool_false(self)
```

AST · строки 407–408

```
408 Вызывает self.assertEqual(tokenize('false'), [False])
```

<a id="sym-2109784"></a>

## test_symbol

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 410 · function

```
test_symbol(self)
```

AST · строки 410–413

```
411 Записывает в toks значение tokenize('MyVar')
412 Вызывает self.assertEqual(toks, [Symbol('MyVar')])
413 Вызывает self.assertIsInstance(toks[0], Symbol)
```

<a id="sym-2109785"></a>

## test_symbol_with_pipe

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 415 · function

```
test_symbol_with_pipe(self)
```

AST · строки 415–418

```
416 Операция — """Type IDs with | are valid symbols — core advantage over Python IDL."""
417 Записывает в toks значение tokenize('Math|Float|sin(degrees)')
418 Вызывает self.assertEqual(toks, [Symbol('Math|Float|sin(degrees)')])
```

<a id="sym-2109786"></a>

## test_keyword_symbol

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 420 · function

```
test_keyword_symbol(self)
```

AST · строки 420–423

```
421 Записывает в toks значение tokenize(':PinName')
422 Вызывает self.assertEqual(toks, [Symbol(':PinName')])
423 Вызывает self.assertTrue(str(toks[0]).startswith(':'))
```

<a id="sym-2109787"></a>

## test_string_literal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 425 · function

```
test_string_literal(self)
```

AST · строки 425–428

```
426 Записывает в toks значение tokenize('"hello world"')
427 Вызывает self.assertEqual(toks, ['hello world'])
428 Вызывает self.assertNotIsInstance(toks[0], Symbol)
```

<a id="sym-2109788"></a>

## test_string_escape

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 430 · function

```
test_string_escape(self)
```

AST · строки 430–432

```
431 Записывает в toks значение tokenize(r'"say \"hi\""')
432 Вызывает self.assertEqual(toks, ['say "hi"'])
```

<a id="sym-2109789"></a>

## test_string_backslash_escape

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 434 · function

```
test_string_backslash_escape(self)
```

AST · строки 434–436

```
435 Записывает в toks значение tokenize(r'"C:\\path"')
436 Вызывает self.assertEqual(toks, ['C:\\path'])
```

<a id="sym-2109790"></a>

## test_string_backslash_and_quote_escape

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 438 · function

```
test_string_backslash_and_quote_escape(self)
```

AST · строки 438–440

```
439 Записывает в toks значение tokenize(r'"a\\\"b"')
440 Вызывает self.assertEqual(toks, ['a\\"b'])
```

<a id="sym-2109791"></a>

## test_comment_stripped

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 442 · function

```
test_comment_stripped(self)
```

AST · строки 442–444

```
443 Записывает в toks значение tokenize('foo ; this is a comment\nbar')
444 Вызывает self.assertEqual(toks, [Symbol('foo'), Symbol('bar')])
```

<a id="sym-2109792"></a>

## test_comment_only_line

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 446 · function

```
test_comment_only_line(self)
```

AST · строки 446–447

```
447 Вызывает self.assertEqual(tokenize('; whole line comment'), [])
```

<a id="sym-2109793"></a>

## test_unterminated_string_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 449 · function

```
test_unterminated_string_raises(self)
```

AST · строки 449–451

```
450 В контексте — with self.assertRaises(RuntimeError)
451   Вызывает tokenize('"unclosed')
```

<a id="sym-2109794"></a>

## test_quoted_keyword

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 453 · function

```
test_quoted_keyword(self)
```

AST · строки 453–454

```
454 Вызывает self.assertEqual(tokenize(':"Is Valid"'), [Symbol(':Is Valid')])
```

<a id="sym-2109795"></a>

## test_quoted_keyword_with_multiple_spaces

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 456 · function

```
test_quoted_keyword_with_multiple_spaces(self)
```

AST · строки 456–457

```
457 Вызывает self.assertEqual(tokenize(':"Array Element"'), [Symbol(':Array Element')])
```

<a id="sym-2109796"></a>

## test_quoted_keyword_in_list

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 459 · function

```
test_quoted_keyword_in_list(self)
```

AST · строки 459–462

```
460 Вызывает self.assertEqual( tokenize('(:"Is Not Valid")'), [Symbol('('), Symbol(':Is Not Valid'), Symbol(')')])
```

<a id="sym-2109797"></a>

## test_quoted_keyword_backslash_escape

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 464 · function

```
test_quoted_keyword_backslash_escape(self)
```

AST · строки 464–465

```
465 Вызывает self.assertEqual(tokenize(r':"C:\\pin"'), [Symbol(':C:\\pin')])
```

<a id="sym-2109798"></a>

## test_quoted_keyword_unterminated_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 467 · function

```
test_quoted_keyword_unterminated_raises(self)
```

AST · строки 467–469

```
468 В контексте — with self.assertRaises(RuntimeError)
469   Вызывает tokenize(':"unterminated')
```

<a id="sym-2109799"></a>

## test_empty

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 474 · function

```
test_empty(self)
```

AST · строки 474–475

```
475 Вызывает self.assertEqual(parse(''), [])
```

<a id="sym-2109800"></a>

## test_atom

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 477 · function

```
test_atom(self)
```

AST · строки 477–478

```
478 Вызывает self.assertEqual(parse('42'), [42])
```

<a id="sym-2109801"></a>

## test_simple_list

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 480 · function

```
test_simple_list(self)
```

AST · строки 480–481

```
481 Вызывает self.assertEqual(parse('(a b c)'), [[Symbol('a'), Symbol('b'), Symbol('c')]])
```

<a id="sym-2109802"></a>

## test_nested_list

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 483 · function

```
test_nested_list(self)
```

AST · строки 483–485

```
484 Записывает в result значение parse('(a (b c) d)')
485 Вызывает self.assertEqual(result, [[Symbol('a'), [Symbol('b'), Symbol('c')], Symbol('d')]])
```

<a id="sym-2109803"></a>

## test_multiple_top_level_forms

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 487 · function

```
test_multiple_top_level_forms(self)
```

AST · строки 487–489

```
488 Записывает в result значение parse('(event A) (event B)')
489 Вызывает self.assertEqual(len(result), 2)
```

<a id="sym-2109804"></a>

## test_type_id_with_parens_in_symbol

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 491 · function

```
test_type_id_with_parens_in_symbol(self)
```

AST · строки 491–493

```
492 Записывает в result значение parse('(Math|Float|sin(degrees) x)')
493 Вызывает self.assertEqual(result[0][0], Symbol('Math|Float|sin(degrees)'))
```

<a id="sym-2109805"></a>

## test_keyword_in_list

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 495 · function

```
test_keyword_in_list(self)
```

AST · строки 495–497

```
496 Записывает в result значение parse('(f :Pin 1)')
497 Вызывает self.assertEqual(result[0][1], Symbol(':Pin'))
```

<a id="sym-2109806"></a>

## test_unclosed_paren_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 499 · function

```
test_unclosed_paren_raises(self)
```

AST · строки 499–501

```
500 В контексте — with self.assertRaises(RuntimeError)
501   Вызывает parse('(a b')
```

<a id="sym-2109807"></a>

## test_unexpected_close_paren_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 503 · function

```
test_unexpected_close_paren_raises(self)
```

AST · строки 503–505

```
504 В контексте — with self.assertRaises(RuntimeError)
505   Вызывает parse(')')
```

<a id="sym-2109808"></a>

## test_bool_literals

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 507 · function

```
test_bool_literals(self)
```

AST · строки 507–510

```
508 Записывает в result значение parse('(f true false)')
509 Вызывает self.assertIs(result[0][1], True)
510 Вызывает self.assertIs(result[0][2], False)
```

<a id="sym-2109809"></a>

## test_event_creates_entry_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 519 · function

```
test_event_creates_entry_node(self)
```

AST · строки 519–521

```
520 Вызывает self._run('(event EventBeginPlay)')
521 Вызывает self.assertIn('AddEvent|EventBeginPlay', self._created)
```

<a id="sym-2109810"></a>

## test_event_body_stmt_created

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 523 · function

```
test_event_body_stmt_created(self)
```

AST · строки 523–525

```
524 Вызывает self._run('(event EventBeginPlay\n  (Development|PrintString "hi"))')
525 Вызывает self.assertIn('Development|PrintString', self._created)
```

<a id="sym-2109811"></a>

## test_multiple_events

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 527 · function

```
test_multiple_events(self)
```

AST · строки 527–530

```
528 Вызывает self._run('(event EventBeginPlay)\n(event EventTick)')
529 Вызывает self.assertIn('AddEvent|EventBeginPlay', self._created)
530 Вызывает self.assertIn('AddEvent|EventTick', self._created)
```

<a id="sym-2109812"></a>

## test_event_prefix_in_name_is_stripped

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 532 · function

```
test_event_prefix_in_name_is_stripped(self)
```

AST · строки 532–536

```
533 Операция — """LLM using the type_id 'AddEvent|Foo' as the event name should create 'AddEvent|Foo', not 'AddEvent|AddEvent|Foo'."""
534 Вызывает self._run('(event AddEvent|ResetCooldown)')
535 Вызывает self.assertIn('AddEvent|ResetCooldown', self._created)
536 Вызывает self.assertNotIn('AddEvent|AddEvent|ResetCooldown', self._created)
```

<a id="sym-2109813"></a>

## test_custom_event_creates_custom_type_id

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 538 · function

```
test_custom_event_creates_custom_type_id(self)
```

AST · строки 538–540

```
539 Вызывает self._run('(event Custom|OnDamageTaken)')
540 Вызывает self.assertIn('AddEvent|Custom|OnDamageTaken', self._created)
```

<a id="sym-2109814"></a>

## test_wrong_top_level_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 542 · function

```
test_wrong_top_level_raises(self)
```

AST · строки 542–544

```
543 В контексте — with self.assertRaises(RuntimeError)
544   Вызывает self._run('(bind x 1)')
```

<a id="sym-2109815"></a>

## test_bad_head_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 546 · function

```
test_bad_head_raises(self)
```

AST · строки 546–548

```
547 В контексте — with self.assertRaises(RuntimeError)
548   Вызывает self._run('(loop Foo)')
```

<a id="sym-2109816"></a>

## test_self_binding_available

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 550 · function

```
test_self_binding_available(self)
```

AST · строки 550–552

```
551 Вызывает self._run('(event EventBeginPlay\n  (Development|PrintString self))')
552 Вызывает self.assertIn('Variables|Getareferencetoself', self._created)
```

<a id="sym-2109817"></a>

## test_self_binding_not_created_when_param_named_self

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 554 · function

```
test_self_binding_not_created_when_param_named_self(self)
```

AST · строки 554–566

```
555 Операция — """If an event param is named 'self', no Self Reference node is created."""
556 Записывает в node значение _FakeNode('AddEvent|Foo')
557 Записывает в node._info значение _FakeNodeInfo( type_id='AddEvent|Foo', input_pins=[], output_pins=[ _FakePin('execute', _EXEC_TYPE, object()), _FakePin('self', 'object', object()), ], )
565 Вызывает self._run('(event Foo)', existing_nodes=[node])
566 Вызывает self.assertNotIn('Variables|Getareferencetoself', self._created)
```

<a id="sym-2109818"></a>

## test_fn_missing_param_list_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 571 · function

```
test_fn_missing_param_list_raises(self)
```

AST · строки 571–573

```
572 В контексте — with self.assertRaises(RuntimeError)
573   Вызывает self._run('(fn DoubleIt)')
```

<a id="sym-2109819"></a>

## test_fn_body_creates_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 575 · function

```
test_fn_body_creates_node(self)
```

AST · строки 575–577

```
576 Вызывает self._run('(fn DoubleIt ()\n  (Development|PrintString "x"))')
577 Вызывает self.assertIn('Development|PrintString', self._created)
```

<a id="sym-2109820"></a>

## test_fn_param_not_in_graph_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 579 · function

```
test_fn_param_not_in_graph_raises(self)
```

AST · строки 579–581

```
580 В контексте — with self.assertRaisesRegex(RuntimeError, 'not found in graph')
581   Вызывает self._run('(fn DoubleIt (Value)\n  (Development|PrintString "x"))')
```

<a id="sym-2109821"></a>

## test_bind_single_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 590 · function

```
test_bind_single_output(self)
```

AST · строки 590–592

```
591 Вызывает self._run('(event Foo\n  (bind x (Math|Vector|MakeVector 1.0 2.0 3.0)))')
592 Вызывает self.assertIn('Math|Vector|MakeVector', self._created)
```

<a id="sym-2109822"></a>

## test_bind_multi_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 594 · function

```
test_bind_multi_output(self)
```

AST · строки 594–597

```
595 Записывает в vec значение '(Math|Vector|MakeVector 1.0 2.0 3.0)'
596 Вызывает self._run(f'(event Foo\n  (bind v {vec})\n  (bind (x y z) (Math|Vector|BreakVector v)))')
597 Вызывает self.assertIn('Math|Vector|BreakVector', self._created)
```

<a id="sym-2109823"></a>

## test_bind_then_use_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 599 · function

```
test_bind_then_use_variable(self)
```

AST · строки 599–605

```
600 Вызывает self._run( '(event Foo\n' '  (bind x (Math|Vector|MakeVector 0.0 0.0 0.0))\n' '  (Development|PrintString x))')
604 Вызывает self.assertIn('Math|Vector|MakeVector', self._created)
605 Вызывает self.assertIn('Development|PrintString', self._created)
```

<a id="sym-2109824"></a>

## test_undefined_variable_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 607 · function

```
test_undefined_variable_raises(self)
```

AST · строки 607–609

```
608 В контексте — with self.assertRaises(RuntimeError)
609   Вызывает self._run('(event Foo\n  (Development|PrintString undefined_var))')
```

<a id="sym-2109825"></a>

## test_bind_requires_target_and_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 611 · function

```
test_bind_requires_target_and_expr(self)
```

AST · строки 611–613

```
612 В контексте — with self.assertRaises(RuntimeError)
613   Вызывает self._run('(event Foo\n  (bind))')
```

<a id="sym-2109826"></a>

## test_bind_multi_too_many_targets_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 615 · function

```
test_bind_multi_too_many_targets_raises(self)
```

AST · строки 615–617

```
616 В контексте — with self.assertRaises(RuntimeError)
617   Вызывает self._run('(event Foo\n  (bind (x y z w) (Math|Vector|BreakVector MyVec)))')
```

<a id="sym-2109827"></a>

## test_bind_literal_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 619 · function

```
test_bind_literal_raises(self)
```

AST · строки 619–621

```
620 В контексте — with self.assertRaises(RuntimeError)
621   Вызывает self._run('(event Foo\n  (bind x 42))')
```

<a id="sym-2109828"></a>

## test_rebind_same_name_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 623 · function

```
test_rebind_same_name_raises(self)
```

AST · строки 623–628

```
624 В контексте — with self.assertRaises(RuntimeError)
625   Вызывает self._run( '(event Foo\n' '  (bind x (Math|Vector|MakeVector 1.0 0.0 0.0))\n' '  (bind x (Math|Vector|MakeVector 0.0 1.0 0.0)))')
```

<a id="sym-2109829"></a>

## test_rebind_in_while_body_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 630 · function

```
test_rebind_in_while_body_raises(self)
```

AST · строки 630–636

```
631 В контексте — with self.assertRaises(RuntimeError)
632   Вызывает self._run( '(event Foo\n' '  (bind n (Math|Vector|MakeVector 1.0 0.0 0.0))\n' '  (while (== 1 1)\n' '    (bind n (Math|Vector|MakeVector 0.0 1.0 0.0))))')
```

<a id="sym-2109830"></a>

## test_rebind_multi_output_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 638 · function

```
test_rebind_multi_output_raises(self)
```

AST · строки 638–643

```
639 В контексте — with self.assertRaises(RuntimeError)
640   Вызывает self._run( '(event Foo\n' '  (bind (x y z) (Math|Vector|BreakVector (Math|Vector|MakeVector 1.0 0.0 0.0)))\n' '  (bind (x y z) (Math|Vector|BreakVector (Math|Vector|MakeVector 0.0 1.0 0.0))))')
```

<a id="sym-2109831"></a>

## test_bind_exec_cont_creates_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 645 · function

```
test_bind_exec_cont_creates_node(self)
```

AST · строки 645–651

```
646 Вызывает self._run( '(event Foo\n' '  (bind actor (Utilities|Casting|CastToActor :Object "x")\n' '    (:then)\n' '    (:CastFailed)))')
651 Вызывает self.assertIn('Utilities|Casting|CastToActor', self._created)
```

<a id="sym-2109832"></a>

## test_bind_exec_cont_name_available_in_body

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 653 · function

```
test_bind_exec_cont_name_available_in_body(self)
```

AST · строки 653–660

```
654 Вызывает self._run( '(event Foo\n' '  (bind actor (Utilities|Casting|CastToActor :Object "x")\n' '    (:then (Development|PrintString :InString actor))))')
658 Записывает в cast_node значение self._node_of_type('Utilities|Casting|CastToActor')
659 Записывает в print_node значение self._node_of_type('Development|PrintString')
660 Вызывает self.assertConnected(self._data_out(cast_node), self._named_in(print_node, 'InString'))
```

<a id="sym-2109833"></a>

## test_bind_exec_cont_name_not_in_outer_scope

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 662 · function

```
test_bind_exec_cont_name_not_in_outer_scope(self)
```

AST · строки 662–668

```
663 В контексте — with self.assertRaises(RuntimeError)
664   Вызывает self._run( '(event Foo\n' '  (bind actor (Utilities|Casting|CastToActor :Object "x")\n' '    (:then))\n' '  (Development|PrintString :InString actor))')
```

<a id="sym-2109834"></a>

## test_bind_exec_cont_non_cont_extra_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 670 · function

```
test_bind_exec_cont_non_cont_extra_raises(self)
```

AST · строки 670–676

```
671 В контексте — with self.assertRaises(RuntimeError)
672   Вызывает self._run( '(event Foo\n' '  (bind actor (Utilities|Casting|CastToActor :Object "x")\n' '    (:then)\n' '    "junk"))')
```

<a id="sym-2109835"></a>

## test_bind_multi_target_with_exec_cont_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 678 · function

```
test_bind_multi_target_with_exec_cont_raises(self)
```

AST · строки 678–683

```
679 В контексте — with self.assertRaises(RuntimeError)
680   Вызывает self._run( '(event Foo\n' '  (bind (a b) (Utilities|Casting|CastToActor :Object "x")\n' '    (:then)))')
```

<a id="sym-2109836"></a>

## test_positional_args_set_pin_values

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 692 · function

```
test_positional_args_set_pin_values(self)
```

AST · строки 692–695

```
693 Вызывает self._run('(event Foo\n  (Development|PrintString "hello"))')
694 Записывает в values значение [v for _, v in self._pin_values]
695 Вызывает self.assertIn('hello', values)
```

<a id="sym-2109837"></a>

## test_keyword_arg

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 697 · function

```
test_keyword_arg(self)
```

AST · строки 697–702

```
698 Вызывает self._run( '(event Foo\n' '  (Development|PrintString :InString "world"))')
701 Записывает в values значение [v for _, v in self._pin_values]
702 Вызывает self.assertIn('world', values)
```

<a id="sym-2109838"></a>

## test_positional_after_keyword_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 704 · function

```
test_positional_after_keyword_raises(self)
```

AST · строки 704–706

```
705 В контексте — with self.assertRaises(RuntimeError)
706   Вызывает self._run('(event Foo\n  (Development|PrintString :InString "x" "extra"))')
```

<a id="sym-2109839"></a>

## test_too_many_positional_args_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 708 · function

```
test_too_many_positional_args_raises(self)
```

AST · строки 708–710

```
709 В контексте — with self.assertRaises(RuntimeError)
710   Вызывает self._run('(event Foo\n  (Development|PrintString "a" "b"))')
```

<a id="sym-2109840"></a>

## test_unknown_keyword_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 712 · function

```
test_unknown_keyword_raises(self)
```

AST · строки 712–714

```
713 В контексте — with self.assertRaises(RuntimeError)
714   Вызывает self._run('(event Foo\n  (Development|PrintString :NoSuchPin "x"))')
```

<a id="sym-2109841"></a>

## test_keyword_with_no_value_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 716 · function

```
test_keyword_with_no_value_raises(self)
```

AST · строки 716–718

```
717 В контексте — with self.assertRaises(RuntimeError)
718   Вызывает self._run('(event Foo\n  (Development|PrintString :InString))')
```

<a id="sym-2109842"></a>

## test_duplicate_keyword_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 720 · function

```
test_duplicate_keyword_raises(self)
```

AST · строки 720–722

```
721 В контексте — with self.assertRaises(RuntimeError)
722   Вызывает self._run('(event Foo\n  (Development|PrintString :InString "a" :InString "b"))')
```

<a id="sym-2109843"></a>

## test_integer_literal_set_as_string

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 724 · function

```
test_integer_literal_set_as_string(self)
```

AST · строки 724–727

```
725 Вызывает self._run('(event Foo\n  (Development|PrintString 42))')
726 Записывает в values значение [v for _, v in self._pin_values]
727 Вызывает self.assertIn('42', values)
```

<a id="sym-2109844"></a>

## test_float_literal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 729 · function

```
test_float_literal(self)
```

AST · строки 729–732

```
730 Вызывает self._run('(event Foo\n  (Development|PrintString 3.14))')
731 Записывает в values значение [v for _, v in self._pin_values]
732 Вызывает self.assertIn('3.14', values)
```

<a id="sym-2109845"></a>

## test_bool_true_literal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 734 · function

```
test_bool_true_literal(self)
```

AST · строки 734–737

```
735 Вызывает self._run('(event Foo\n  (Development|PrintString true))')
736 Записывает в values значение [v for _, v in self._pin_values]
737 Вызывает self.assertIn('true', values)
```

<a id="sym-2109846"></a>

## test_bool_false_literal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 739 · function

```
test_bool_false_literal(self)
```

AST · строки 739–742

```
740 Вызывает self._run('(event Foo\n  (Development|PrintString false))')
741 Записывает в values значение [v for _, v in self._pin_values]
742 Вызывает self.assertIn('false', values)
```

<a id="sym-2109847"></a>

## test_type_id_with_parens_works

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 744 · function

```
test_type_id_with_parens_works(self)
```

AST · строки 744–747

```
745 Операция — """Type IDs containing ( and ) are passed verbatim — no encoding needed."""
746 Вызывает self._run('(event Foo\n  (Math|Float|sin(degrees) 45.0))')
747 Вызывает self.assertIn('Math|Float|sin(degrees)', self._created)
```

<a id="sym-2109848"></a>

## test_type_id_with_pipe_works

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 749 · function

```
test_type_id_with_pipe_works(self)
```

AST · строки 749–751

```
750 Вызывает self._run('(event Foo\n  (Some|Deep|Node|Path "x"))')
751 Вызывает self.assertIn('Some|Deep|Node|Path', self._created)
```

<a id="sym-2109849"></a>

## _run_op

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 760 · function

```
_run_op(self, op: str)
```

AST · строки 760–761

```
761 Вызывает self._run(f'(event Foo\n  (bind x ({op} 1 2)))')
```

<a id="sym-2109850"></a>

## test_add

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 763 · function

```
test_add(self)
```

AST · строки 763–765

```
764 Вызывает self._run_op('+')
765 Вызывает self.assertIn('Utilities|Operators|Add', self._created)
```

<a id="sym-2109851"></a>

## test_subtract

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 767 · function

```
test_subtract(self)
```

AST · строки 767–769

```
768 Вызывает self._run_op('-')
769 Вызывает self.assertIn('Utilities|Operators|Subtract', self._created)
```

<a id="sym-2109852"></a>

## test_multiply

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 771 · function

```
test_multiply(self)
```

AST · строки 771–773

```
772 Вызывает self._run_op('*')
773 Вызывает self.assertIn('Utilities|Operators|Multiply', self._created)
```

<a id="sym-2109853"></a>

## test_divide

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 775 · function

```
test_divide(self)
```

AST · строки 775–777

```
776 Вызывает self._run_op('/')
777 Вызывает self.assertIn('Utilities|Operators|Divide', self._created)
```

<a id="sym-2109854"></a>

## test_modulo

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 779 · function

```
test_modulo(self)
```

AST · строки 779–781

```
780 Вызывает self._run_op('%')
781 Вызывает self.assertIn('Utilities|Operators|Modulo', self._created)
```

<a id="sym-2109855"></a>

## test_equal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 783 · function

```
test_equal(self)
```

AST · строки 783–785

```
784 Вызывает self._run_op('==')
785 Вызывает self.assertIn('Utilities|Operators|Equal(==)', self._created)
```

<a id="sym-2109856"></a>

## test_not_equal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 787 · function

```
test_not_equal(self)
```

AST · строки 787–789

```
788 Вызывает self._run_op('!=')
789 Вызывает self.assertIn('Utilities|Operators|NotEqual(!=)', self._created)
```

<a id="sym-2109857"></a>

## test_less

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 791 · function

```
test_less(self)
```

AST · строки 791–793

```
792 Вызывает self._run_op('<')
793 Вызывает self.assertIn('Utilities|Operators|Less(<)', self._created)
```

<a id="sym-2109858"></a>

## test_less_equal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 795 · function

```
test_less_equal(self)
```

AST · строки 795–797

```
796 Вызывает self._run_op('<=')
797 Вызывает self.assertIn('Utilities|Operators|LessEqual(<=)', self._created)
```

<a id="sym-2109859"></a>

## test_greater

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 799 · function

```
test_greater(self)
```

AST · строки 799–801

```
800 Вызывает self._run_op('>')
801 Вызывает self.assertIn('Utilities|Operators|Greater(>)', self._created)
```

<a id="sym-2109860"></a>

## test_greater_equal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 803 · function

```
test_greater_equal(self)
```

AST · строки 803–805

```
804 Вызывает self._run_op('>=')
805 Вызывает self.assertIn('Utilities|Operators|GreaterEqual(>=)', self._created)
```

<a id="sym-2109861"></a>

## test_and

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 807 · function

```
test_and(self)
```

AST · строки 807–809

```
808 Вызывает self._run_op('and')
809 Вызывает self.assertIn('Math|Boolean|ANDBoolean', self._created)
```

<a id="sym-2109862"></a>

## test_or

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 811 · function

```
test_or(self)
```

AST · строки 811–813

```
812 Вызывает self._run_op('or')
813 Вызывает self.assertIn('Math|Boolean|ORBoolean', self._created)
```

<a id="sym-2109863"></a>

## test_xor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 815 · function

```
test_xor(self)
```

AST · строки 815–817

```
816 Вызывает self._run_op('xor')
817 Вызывает self.assertIn('Math|Boolean|XORBoolean', self._created)
```

<a id="sym-2109864"></a>

## test_add_with_string_operand_uses_append

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 819 · function

```
test_add_with_string_operand_uses_append(self)
```

AST · строки 819–827

```
820 Цикл — for code in ( '(event Foo\n  (bind x (+ "hello" " world")))', '(event Foo\n  (bind x (+ 1 " suffix")))', )
824   Вызывает self.setUp()
825   Вызывает self._run(code)
826   Вызывает self.assertIn('Utilities|String|Append', self._created)
827   Вызывает self.assertNotIn('Utilities|Operators|Add', self._created)
```

<a id="sym-2109865"></a>

## test_add_with_numeric_literals_uses_add

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 829 · function

```
test_add_with_numeric_literals_uses_add(self)
```

AST · строки 829–832

```
830 Вызывает self._run('(event Foo\n  (bind x (+ 1 2)))')
831 Вызывает self.assertIn('Utilities|Operators|Add', self._created)
832 Вызывает self.assertNotIn('Utilities|String|Append', self._created)
```

<a id="sym-2109866"></a>

## test_not

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 834 · function

```
test_not(self)
```

AST · строки 834–836

```
835 Вызывает self._run('(event Foo\n  (bind x (not true)))')
836 Вызывает self.assertIn('Math|Boolean|NOTBoolean', self._created)
```

<a id="sym-2109867"></a>

## test_neg

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 838 · function

```
test_neg(self)
```

AST · строки 838–842

```
839 Вызывает self._run('(event Foo\n  (bind x (neg 5)))')
840 Вызывает self.assertIn('Utilities|Operators|Subtract', self._created)
841 Записывает в values значение [v for _, v in self._pin_values]
842 Вызывает self.assertIn('0', values)
```

<a id="sym-2109868"></a>

## test_binop_wrong_arg_count_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 844 · function

```
test_binop_wrong_arg_count_raises(self)
```

AST · строки 844–850

```
845 Цикл — for code in ( '(event Foo\n  (bind x (+ 1)))', '(event Foo\n  (bind x (+ 1 2 3)))', )
849   В контексте — with self.assertRaises(RuntimeError)
850     Вызывает self._run(code)
```

<a id="sym-2109869"></a>

## test_not_wrong_arg_count_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 852 · function

```
test_not_wrong_arg_count_raises(self)
```

AST · строки 852–858

```
853 Цикл — for code in ( '(event Foo\n  (bind x (not)))', '(event Foo\n  (bind x (not true false)))', )
857   В контексте — with self.assertRaises(RuntimeError)
858     Вызывает self._run(code)
```

<a id="sym-2109870"></a>

## test_neg_wrong_arg_count_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 860 · function

```
test_neg_wrong_arg_count_raises(self)
```

AST · строки 860–866

```
861 Цикл — for code in ( '(event Foo\n  (bind x (neg)))', '(event Foo\n  (bind x (neg 1 2)))', )
865   В контексте — with self.assertRaises(RuntimeError)
866     Вызывает self._run(code)
```

<a id="sym-2109871"></a>

## _run_comp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 875 · function

```
_run_comp(self, attr: str, break_type: str)
```

AST · строки 875–880

```
876 Вызывает self._run( f'(event Foo\n' f'  (bind v (Math|Vector|MakeVector 0.0 0.0 0.0))\n' f'  (bind c (.{attr} v)))')
880 Вызывает self.assertIn(break_type, self._created)
```

<a id="sym-2109872"></a>

## test_x

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 882 · function

```
test_x(self)
```

AST · строки 882–883

```
883 Вызывает self._run_comp('x', 'Math|Vector|BreakVector')
```

<a id="sym-2109873"></a>

## test_y

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 885 · function

```
test_y(self)
```

AST · строки 885–886

```
886 Вызывает self._run_comp('y', 'Math|Vector|BreakVector')
```

<a id="sym-2109874"></a>

## test_z

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 888 · function

```
test_z(self)
```

AST · строки 888–889

```
889 Вызывает self._run_comp('z', 'Math|Vector|BreakVector')
```

<a id="sym-2109875"></a>

## test_pitch

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 891 · function

```
test_pitch(self)
```

AST · строки 891–892

```
892 Вызывает self._run_comp('pitch', 'Math|Rotator|BreakRotator')
```

<a id="sym-2109876"></a>

## test_pitch_wires_pitch_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 894 · function

```
test_pitch_wires_pitch_pin(self)
```

AST · строки 894–903

```
895 Вызывает self._run( '(event Foo\n' '  (bind r (Math|Rotator|MakeRotator 0.0 0.0 0.0))\n' '  (Development|PrintString (.pitch r)))')
899 Записывает в break_node значение self._node_of_type('Math|Rotator|BreakRotator')
900 Записывает в printer значение self._node_of_type('Development|PrintString')
901 Вызывает self.assertConnected( self._named_out(break_node, 'Pitch'), self._named_in(printer, 'InString'))
```

<a id="sym-2109877"></a>

## test_yaw

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 905 · function

```
test_yaw(self)
```

AST · строки 905–906

```
906 Вызывает self._run_comp('yaw', 'Math|Rotator|BreakRotator')
```

<a id="sym-2109878"></a>

## test_yaw_wires_yaw_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 908 · function

```
test_yaw_wires_yaw_pin(self)
```

AST · строки 908–917

```
909 Вызывает self._run( '(event Foo\n' '  (bind r (Math|Rotator|MakeRotator 0.0 0.0 0.0))\n' '  (Development|PrintString (.yaw r)))')
913 Записывает в break_node значение self._node_of_type('Math|Rotator|BreakRotator')
914 Записывает в printer значение self._node_of_type('Development|PrintString')
915 Вызывает self.assertConnected( self._named_out(break_node, 'Yaw'), self._named_in(printer, 'InString'))
```

<a id="sym-2109879"></a>

## test_roll

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 919 · function

```
test_roll(self)
```

AST · строки 919–920

```
920 Вызывает self._run_comp('roll', 'Math|Rotator|BreakRotator')
```

<a id="sym-2109880"></a>

## test_location

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 922 · function

```
test_location(self)
```

AST · строки 922–923

```
923 Вызывает self._run_comp('location', 'Math|Transform|BreakTransform')
```

<a id="sym-2109881"></a>

## test_rotation

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 925 · function

```
test_rotation(self)
```

AST · строки 925–926

```
926 Вызывает self._run_comp('rotation', 'Math|Transform|BreakTransform')
```

<a id="sym-2109882"></a>

## test_scale

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 928 · function

```
test_scale(self)
```

AST · строки 928–929

```
929 Вызывает self._run_comp('scale', 'Math|Transform|BreakTransform')
```

<a id="sym-2109883"></a>

## test_unsupported_attr_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 931 · function

```
test_unsupported_attr_raises(self)
```

AST · строки 931–933

```
932 В контексте — with self.assertRaises(RuntimeError)
933   Вызывает self._run('(event Foo\n  (bind c (.w v)))')
```

<a id="sym-2109884"></a>

## test_if_creates_branch_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 942 · function

```
test_if_creates_branch_node(self)
```

AST · строки 942–944

```
943 Вызывает self._run('(event Foo\n  (if true\n    (Development|PrintString "yes")))')
944 Вызывает self.assertIn('Utilities|FlowControl|Branch', self._created)
```

<a id="sym-2109885"></a>

## test_if_then_only

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 946 · function

```
test_if_then_only(self)
```

AST · строки 946–948

```
947 Вызывает self._run('(event Foo\n  (if true\n    (Development|PrintString "y")))')
948 Вызывает self.assertIn('Development|PrintString', self._created)
```

<a id="sym-2109886"></a>

## test_if_else

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 950 · function

```
test_if_else(self)
```

AST · строки 950–957

```
951 Вызывает self._run( '(event Foo\n' '  (if true\n' '    (Development|PrintString "yes")\n' '    (else\n' '      (Development|PrintString "no"))))')
957 Вызывает self.assertEqual(self._created.count('Development|PrintString'), 2)
```

<a id="sym-2109887"></a>

## test_nested_if_in_else

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 959 · function

```
test_nested_if_in_else(self)
```

AST · строки 959–967

```
960 Вызывает self._run( '(event Foo\n' '  (if true\n' '    (Development|PrintString "a")\n' '    (else\n' '      (if false\n' '        (Development|PrintString "b")))))')
967 Вызывает self.assertEqual(self._created.count('Utilities|FlowControl|Branch'), 2)
```

<a id="sym-2109888"></a>

## test_if_missing_condition_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 969 · function

```
test_if_missing_condition_raises(self)
```

AST · строки 969–971

```
970 В контексте — with self.assertRaises(RuntimeError)
971   Вызывает self._run('(event Foo\n  (if))')
```

<a id="sym-2109889"></a>

## test_code_after_if_runs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 973 · function

```
test_code_after_if_runs(self)
```

AST · строки 973–989

```
974 Цикл — for code in ( '(event Foo\n' '  (if true\n' '    (Development|PrintString "yes"))\n' '  (Math|Vector|MakeVector 1.0 2.0 3.0))', '(event Foo\n' '  (if true\n' '    (Development|PrintString "yes")\n' '    (else\n' '      (Development|PrintString "no")))\n' '  (Math|Vector|MakeVector 1.0 2.0 3.0))', )
987   Вызывает self.setUp()
988   Вызывает self._run(code)
989   Вызывает self.assertIn('Math|Vector|MakeVector', self._created)
```

<a id="sym-2109890"></a>

## test_for_range_creates_for_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 998 · function

```
test_for_range_creates_for_loop(self)
```

AST · строки 998–1000

```
999 Вызывает self._run('(event Foo\n  (for _ (range 5)\n    (Development|PrintString "x")))')
1000 Вызывает self.assertIn('Utilities|FlowControl|ForLoop', self._created)
```

<a id="sym-2109891"></a>

## test_for_range_sets_last_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1002 · function

```
test_for_range_sets_last_index(self)
```

AST · строки 1002–1005

```
1003 Вызывает self._run('(event Foo\n  (for _ (range 5)))')
1004 Записывает в values значение [v for _, v in self._pin_values]
1005 Вызывает self.assertIn('4', values)
```

<a id="sym-2109892"></a>

## test_for_range_start_stop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1007 · function

```
test_for_range_start_stop(self)
```

AST · строки 1007–1011

```
1008 Вызывает self._run('(event Foo\n  (for _ (range 2 7)))')
1009 Записывает в values значение [v for _, v in self._pin_values]
1010 Вызывает self.assertIn('2', values)
1011 Вызывает self.assertIn('6', values)
```

<a id="sym-2109893"></a>

## test_for_range_too_many_args_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1013 · function

```
test_for_range_too_many_args_raises(self)
```

AST · строки 1013–1015

```
1014 В контексте — with self.assertRaises(RuntimeError)
1015   Вызывает self._run('(event Foo\n  (for _ (range 0 5 2)))')
```

<a id="sym-2109894"></a>

## test_for_range_binds_index_var

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1017 · function

```
test_for_range_binds_index_var(self)
```

AST · строки 1017–1019

```
1018 Вызывает self._run('(event Foo\n  (for i (range 3)\n    (Development|PrintString i)))')
1019 Вызывает self.assertIn('Development|PrintString', self._created)
```

<a id="sym-2109895"></a>

## test_for_each_creates_for_each_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1024 · function

```
test_for_each_creates_for_each_loop(self)
```

AST · строки 1024–1030

```
1025 Вызывает self._run( '(event Foo\n' '  (bind arr (Some|GetArray))\n' '  (for elem arr\n' '    (Development|PrintString elem)))')
1030 Вызывает self.assertIn('Utilities|Array|ForEachLoop', self._created)
```

<a id="sym-2109896"></a>

## test_while_creates_loop_and_body

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1039 · function

```
test_while_creates_loop_and_body(self)
```

AST · строки 1039–1042

```
1040 Вызывает self._run('(event Foo\n  (while true\n    (Development|PrintString "x")))')
1041 Вызывает self.assertIn('Utilities|FlowControl|WhileLoop', self._created)
1042 Вызывает self.assertIn('Development|PrintString', self._created)
```

<a id="sym-2109897"></a>

## test_while_missing_condition_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1044 · function

```
test_while_missing_condition_raises(self)
```

AST · строки 1044–1046

```
1045 В контексте — with self.assertRaises(RuntimeError)
1046   Вызывает self._run('(event Foo\n  (while))')
```

<a id="sym-2109898"></a>

## test_select_creates_select_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1055 · function

```
test_select_creates_select_node(self)
```

AST · строки 1055–1057

```
1056 Вызывает self._run('(event Foo\n  (bind x (select true 1.0 2.0)))')
1057 Вызывает self.assertIn('Utilities|Select', self._created)
```

<a id="sym-2109899"></a>

## test_select_wrong_arg_count_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1059 · function

```
test_select_wrong_arg_count_raises(self)
```

AST · строки 1059–1065

```
1060 Цикл — for code in ( '(event Foo\n  (bind x (select true 1.0)))', '(event Foo\n  (bind x (select true 1.0 2.0 3.0)))', )
1064   В контексте — with self.assertRaises(RuntimeError)
1065     Вызывает self._run(code)
```

<a id="sym-2109900"></a>

## _make_graph_with_return

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1074 · function

```
_make_graph_with_return(self)
```

AST · строки 1074–1076

```
1075 Записывает в ret_node значение _FakeNode('|ReturnNode')
1076 Возвращает [ret_node]
```

<a id="sym-2109901"></a>

## test_return_no_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1078 · function

```
test_return_no_value(self)
```

AST · строки 1078–1081

```
1079 Записывает в nodes значение self._make_graph_with_return()
1080 Вызывает self._run('(event Foo\n  (return))', existing_nodes=nodes)
1081 Вызывает self.assertEqual(self._pin_values, [])
```

<a id="sym-2109902"></a>

## test_return_single_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1083 · function

```
test_return_single_value(self)
```

AST · строки 1083–1087

```
1084 Записывает в nodes значение self._make_graph_with_return()
1085 Вызывает self._run('(event Foo\n  (return 42))', existing_nodes=nodes)
1086 Записывает в values значение [v for _, v in self._pin_values]
1087 Вызывает self.assertIn('42', values)
```

<a id="sym-2109903"></a>

## test_return_too_many_values_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1089 · function

```
test_return_too_many_values_raises(self)
```

AST · строки 1089–1092

```
1090 Записывает в nodes значение self._make_graph_with_return()
1091 В контексте — with self.assertRaises(RuntimeError)
1092   Вызывает self._run('(event Foo\n  (return 1 2))', existing_nodes=nodes)
```

<a id="sym-2109904"></a>

## test_unreachable_code_after_return_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1094 · function

```
test_unreachable_code_after_return_raises(self)
```

AST · строки 1094–1101

```
1095 Записывает в nodes значение self._make_graph_with_return()
1096 В контексте — with self.assertRaises(RuntimeError)
1097   Вызывает self._run( '(event Foo\n' '  (return 1)\n' '  (Development|PrintString "unreachable"))', existing_nodes=nodes)
```

<a id="sym-2109905"></a>

## _make_decompiler_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1108 · function

```
_FakeNodeInfo _make_decompiler_node(type_id: str, position=None)
```

AST · строки 1108–1112

```
1109 Записывает в ni значение _make_node_info(type_id)
1110 Если position is not None
1111   Записывает в ni.position значение position
1112 Возвращает ni
```

<a id="sym-2109906"></a>

## _wire_exec

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1115 · function

```
None _wire_exec(src_ni: _FakeNodeInfo, src_pin_name: str, dst_ni: _FakeNodeInfo, dst_pin_name: str = 'execute')
```

AST · строки 1115–1121

```
1117 Операция — """Connect an exec output of src_ni to an exec input of dst_ni."""
1118 Записывает в src_pin значение next(p for p in src_ni.output_pins if p.name == src_pin_name)
1119 Записывает в dst_pin значение next(p for p in dst_ni.input_pins if p.name == dst_pin_name)
1120 Вызывает src_pin.connected_pins.append(_FakePinID(node=dst_ni, index_id=0))
1121 Вызывает dst_pin.connected_pins.append(_FakePinID(node=src_ni, index_id=0))
```

<a id="sym-2109907"></a>

## _wire_data

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1124 · function

```
None _wire_data(src_ni: _FakeNodeInfo, src_pin_name: str, dst_ni: _FakeNodeInfo, dst_pin_name: str)
```

AST · строки 1124–1132

```
1126 Операция — """Connect a data output of src_ni to a data input of dst_ni (bidirectional)."""
1127 Записывает в src_idx значение next(i for i, p in enumerate(src_ni.output_pins) if p.name == src_pin_name)
1128 Записывает в dst_idx значение next(i for i, p in enumerate(dst_ni.input_pins) if p.name == dst_pin_name)
1129 Записывает в src_pin значение src_ni.output_pins[src_idx]
1130 Записывает в dst_pin значение dst_ni.input_pins[dst_idx]
1131 Вызывает dst_pin.connected_pins.append(_FakePinID(node=src_ni, index_id=src_idx))
1132 Вызывает src_pin.connected_pins.append(_FakePinID(node=dst_ni, index_id=dst_idx))
```

<a id="sym-2109908"></a>

## _run_decompiler

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1135 · function

```
str _run_decompiler(nodes: list)
```

AST · строки 1135–1145

```
1136 Записывает в node_map значение {id(ni): ni for ni in nodes}
1138 Вложенное определение — def get_info(node):
1141 Возвращает blueprint_dsl.Decompiler( None, get_info, lambda g: list(nodes), ).decompile()
```

<a id="sym-2109909"></a>

## _run_decompiler::get_info

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1138 · function

```
_run_decompiler::get_info(node)
```

AST · строки 1138–1139

```
1139 Возвращает node_map[id(node)]
```

<a id="sym-2109910"></a>

## test_single_call_no_outputs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1154 · function

```
test_single_call_no_outputs(self)
```

AST · строки 1154–1161

```
1155 Записывает в event значение _make_node_info('AddEvent|Foo')
1156 Записывает в call значение _make_node_info('Development|PrintString')
1157 Записывает в call.input_pins[1].value значение 'hello'
1158 Вызывает _wire_exec(event, 'then', call)
1159 Записывает в result значение _run_decompiler([event, call])
1160 Вызывает self.assertIn('(Development|PrintString', result)
1161 Вызывает self.assertIn('"hello"', result)
```

<a id="sym-2109911"></a>

## test_call_with_needed_output_gets_bind

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1163 · function

```
test_call_with_needed_output_gets_bind(self)
```

AST · строки 1163–1175

```
1164 Записывает в event значение _make_node_info('AddEvent|Foo')
1165 Записывает в getter значение _make_node_info('Transformation|GetActorLocation')
1166 Записывает в getter.input_pins значение [_FakePin('execute', _EXEC_TYPE)]
1167 Записывает в getter.output_pins значение [_FakePin('then', _EXEC_TYPE), _FakePin('ReturnValue', 'Vector')]
1169 Записывает в printer значение _make_node_info('Development|PrintString')
1170 Вызывает _wire_exec(event, 'then', getter)
1171 Вызывает _wire_exec(getter, 'then', printer)
1172 Вызывает _wire_data(getter, 'ReturnValue', printer, 'InString')
1173 Записывает в result значение _run_decompiler([event, getter, printer])
1174 Вызывает self.assertIn('bind', result)
1175 Вызывает self.assertIn('Transformation|GetActorLocation', result)
```

<a id="sym-2109912"></a>

## test_branch_emits_if

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1180 · function

```
test_branch_emits_if(self)
```

AST · строки 1180–1190

```
1181 Записывает в event значение _make_node_info('AddEvent|Foo')
1182 Записывает в branch значение _make_node_info('Utilities|FlowControl|Branch')
1183 Записывает в branch.input_pins[1].value значение 'true'
1184 Записывает в then_call значение _make_node_info('Development|PrintString')
1185 Записывает в then_call.input_pins[1].value значение 'yes'
1186 Вызывает _wire_exec(event, 'then', branch)
1187 Вызывает _wire_exec(branch, 'then', then_call)
1188 Записывает в result значение _run_decompiler([event, branch, then_call])
1189 Вызывает self.assertIn('(if', result)
1190 Вызывает self.assertIn('(Development|PrintString', result)
```

<a id="sym-2109913"></a>

## test_branch_with_else

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1192 · function

```
test_branch_with_else(self)
```

AST · строки 1192–1203

```
1193 Записывает в event значение _make_node_info('AddEvent|Foo')
1194 Записывает в branch значение _make_node_info('Utilities|FlowControl|Branch')
1195 Записывает в branch.input_pins[1].value значение 'true'
1196 Записывает в then_call значение _make_node_info('Development|PrintString')
1197 Записывает в else_call значение _make_node_info('Development|PrintString')
1198 Вызывает _wire_exec(event, 'then', branch)
1199 Вызывает _wire_exec(branch, 'then', then_call)
1200 Вызывает _wire_exec(branch, 'else', else_call)
1201 Записывает в result значение _run_decompiler([event, branch, then_call, else_call])
1202 Вызывает self.assertIn('(if', result)
1203 Вызывает self.assertIn('(else', result)
```

<a id="sym-2109914"></a>

## test_empty_then_body_flips_condition_to_avoid_placeholder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1205 · function

```
test_empty_then_body_flips_condition_to_avoid_placeholder(self)
```

AST · строки 1205–1219

```
1206 Операция — """When the then-branch is empty, the decompiler flips the condition to avoid (if x _ (else BODY))."""
1207 Записывает в event значение _make_node_info('AddEvent|Foo')
1208 Записывает в branch значение _make_node_info('Utilities|FlowControl|Branch')
1209 Записывает в branch.input_pins[1].value значение 'true'
1210 Записывает в body значение _make_node_info('Development|PrintString')
1211 Записывает в body.input_pins[1].value значение 'on cooldown'
1213 Вызывает _wire_exec(event, 'then', branch)
1214 Вызывает _wire_exec(branch, 'else', body)
1215 Записывает в result значение _run_decompiler([event, branch, body])
1217 Вызывает self.assertNotIn('  _', result, f'Placeholder should be eliminated: {result}')
1218 Вызывает self.assertNotIn('(else', result)
1219 Вызывает self.assertIn('(not true)', result)
```

<a id="sym-2109915"></a>

## test_double_negation_stripped_when_flipping

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1221 · function

```
test_double_negation_stripped_when_flipping(self)
```

AST · строки 1221–1241

```
1222 Операция — """(if (not x) _ (else BODY)) canonicalizes to (if x BODY), not (if (not (not x)) BODY).

    Mirrors the real-world pattern: boolVar → NOT → Branch → else-path, which the
    decompiler should emit as (if boolVar ...) rather than (if (not boolVar) _ (else ...)).
    """
1227 Записывает в event значение _make_node_info('AddEvent|Foo')
1228 Записывает в not_node значение _make_node_info('Math|Boolean|NOTBoolean')
1229 Записывает в not_node.input_pins[0].value значение 'true'
1230 Записывает в branch значение _make_node_info('Utilities|FlowControl|Branch')
1231 Записывает в body значение _make_node_info('Development|PrintString')
1232 Записывает в body.input_pins[1].value значение 'on cooldown'
1233 Вызывает _wire_exec(event, 'then', branch)
1234 Вызывает _wire_data(not_node, 'Result', branch, 'Condition')
1236 Вызывает _wire_exec(branch, 'else', body)
1237 Записывает в result значение _run_decompiler([event, not_node, branch, body])
1239 Вызывает self.assertIn('(if true', result)
1240 Вызывает self.assertNotIn('(not', result)
1241 Вызывает self.assertNotIn('(else', result)
```

<a id="sym-2109916"></a>

## test_shared_post_branch_node_is_outside_if_else

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1243 · function

```
test_shared_post_branch_node_is_outside_if_else(self)
```

AST · строки 1243–1265

```
1244 Операция — """A node reachable from both branches must decompile after the (if ...) block, not inside it."""
1245 Записывает в event значение _make_node_info('AddEvent|Foo')
1246 Записывает в branch значение _make_node_info('Utilities|FlowControl|Branch')
1247 Записывает в branch.input_pins[1].value значение 'true'
1248 Записывает в then_call значение _make_node_info('Development|PrintString')
1249 Записывает в then_call.input_pins[1].value значение 'then'
1250 Записывает в else_call значение _make_node_info('Development|PrintString')
1251 Записывает в else_call.input_pins[1].value значение 'else'
1252 Записывает в end_call значение _make_node_info('Development|PrintString')
1253 Записывает в end_call.input_pins[1].value значение 'end'
1254 Вызывает _wire_exec(event, 'then', branch)
1255 Вызывает _wire_exec(branch, 'then', then_call)
1256 Вызывает _wire_exec(branch, 'else', else_call)
1257 Вызывает _wire_exec(then_call, 'then', end_call)
1258 Вызывает _wire_exec(else_call, 'then', end_call)
1259 Записывает в result значение _run_decompiler([event, branch, then_call, else_call, end_call])
1260 Записывает в lines значение result.splitlines()
1261 Записывает в end_lines значение [l for l in lines if '"end"' in l]
1262 Вызывает self.assertEqual(len(end_lines), 1, f'Expected exactly one "end" line, got: {end_lines}')
1264 Вызывает self.assertRegex(end_lines[0], r'^  \S', f'"end" should be at 2-space indent: {end_lines[0]!r}')
```

<a id="sym-2109917"></a>

## test_nested_if_shared_node_is_outside_all_ifs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1267 · function

```
test_nested_if_shared_node_is_outside_all_ifs(self)
```

AST · строки 1267–1296

```
1268 Операция — """A node reachable from all branches of a nested if must decompile after the outermost if."""
1269 Записывает в event значение _make_node_info('AddEvent|Foo')
1270 Записывает в outer_branch значение _make_node_info('Utilities|FlowControl|Branch')
1271 Записывает в outer_branch.input_pins[1].value значение 'true'
1272 Записывает в inner_branch значение _make_node_info('Utilities|FlowControl|Branch')
1273 Записывает в inner_branch.input_pins[1].value значение 'false'
1274 Записывает в then_a значение _make_node_info('Development|PrintString')
1275 Записывает в then_a.input_pins[1].value значение 'A'
1276 Записывает в then_b значение _make_node_info('Development|PrintString')
1277 Записывает в then_b.input_pins[1].value значение 'B'
1278 Записывает в else_c значение _make_node_info('Development|PrintString')
1279 Записывает в else_c.input_pins[1].value значение 'C'
1280 Записывает в end_call значение _make_node_info('Development|PrintString')
1281 Записывает в end_call.input_pins[1].value значение 'end'
1282 Вызывает _wire_exec(event, 'then', outer_branch)
1283 Вызывает _wire_exec(outer_branch, 'then', inner_branch)
1284 Вызывает _wire_exec(outer_branch, 'else', else_c)
1285 Вызывает _wire_exec(inner_branch, 'then', then_a)
1286 Вызывает _wire_exec(inner_branch, 'else', then_b)
1287 Вызывает _wire_exec(then_a, 'then', end_call)
1288 Вызывает _wire_exec(then_b, 'then', end_call)
1289 Вызывает _wire_exec(else_c, 'then', end_call)
1290 Записывает в result значение _run_decompiler([event, outer_branch, inner_branch, then_a, then_b, else_c, end_call])
1291 Записывает в lines значение result.splitlines()
1292 Записывает в end_lines значение [l for l in lines if '"end"' in l]
1293 Вызывает self.assertEqual(len(end_lines), 1, f'Expected exactly one "end" line, got: {end_lines}')
1295 Вызывает self.assertRegex(end_lines[0], r'^  \S', f'"end" should be at 2-space indent: {end_lines[0]!r}')
```

<a id="sym-2109918"></a>

## test_for_loop_emits_range

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1301 · function

```
test_for_loop_emits_range(self)
```

AST · строки 1301–1312

```
1302 Записывает в event значение _make_node_info('AddEvent|Foo')
1303 Записывает в loop значение _make_node_info('Utilities|FlowControl|ForLoop')
1304 Записывает в loop.input_pins[1].value значение '0'
1305 Записывает в loop.input_pins[2].value значение '4'
1306 Записывает в body значение _make_node_info('Development|PrintString')
1307 Вызывает _wire_exec(event, 'then', loop)
1308 Вызывает _wire_exec(loop, 'LoopBody', body)
1309 Записывает в result значение _run_decompiler([event, loop, body])
1310 Вызывает self.assertIn('(for', result)
1311 Вызывает self.assertIn('(range', result)
1312 Вызывает self.assertIn('5', result)
```

<a id="sym-2109919"></a>

## test_for_loop_with_nonzero_start

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1314 · function

```
test_for_loop_with_nonzero_start(self)
```

AST · строки 1314–1323

```
1315 Записывает в event значение _make_node_info('AddEvent|Foo')
1316 Записывает в loop значение _make_node_info('Utilities|FlowControl|ForLoop')
1317 Записывает в loop.input_pins[1].value значение '2'
1318 Записывает в loop.input_pins[2].value значение '9'
1319 Записывает в body значение _make_node_info('Development|PrintString')
1320 Вызывает _wire_exec(event, 'then', loop)
1321 Вызывает _wire_exec(loop, 'LoopBody', body)
1322 Записывает в result значение _run_decompiler([event, loop, body])
1323 Вызывает self.assertIn('(range 2 10)', result)
```

<a id="sym-2109920"></a>

## test_for_each_emits_for

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1328 · function

```
test_for_each_emits_for(self)
```

AST · строки 1328–1336

```
1329 Записывает в event значение _make_node_info('AddEvent|Foo')
1330 Записывает в loop значение _make_node_info('Utilities|FlowControl|ForEachLoop')
1331 Записывает в loop.input_pins[1].value значение ''
1332 Записывает в body значение _make_node_info('Development|PrintString')
1333 Вызывает _wire_exec(event, 'then', loop)
1334 Вызывает _wire_exec(loop, 'LoopBody', body)
1335 Записывает в result значение _run_decompiler([event, loop, body])
1336 Вызывает self.assertIn('(for', result)
```

<a id="sym-2109921"></a>

## test_while_emits_while

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1341 · function

```
test_while_emits_while(self)
```

AST · строки 1341–1350

```
1342 Записывает в event значение _make_node_info('AddEvent|Foo')
1343 Записывает в loop значение _make_node_info('Utilities|FlowControl|WhileLoop')
1344 Записывает в loop.input_pins[1].value значение 'true'
1345 Записывает в body значение _make_node_info('Development|PrintString')
1346 Вызывает _wire_exec(event, 'then', loop)
1347 Вызывает _wire_exec(loop, 'LoopBody', body)
1348 Записывает в result значение _run_decompiler([event, loop, body])
1349 Вызывает self.assertIn('(while', result)
1350 Вызывает self.assertIn('true', result)
```

<a id="sym-2109922"></a>

## test_return_no_inputs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1355 · function

```
test_return_no_inputs(self)
```

AST · строки 1355–1361

```
1356 Записывает в event значение _make_node_info('AddEvent|Foo')
1357 Записывает в ret значение _make_node_info('|ReturnNode')
1358 Записывает в ret.input_pins значение [_FakePin('execute', _EXEC_TYPE)]
1359 Вызывает _wire_exec(event, 'then', ret)
1360 Записывает в result значение _run_decompiler([event, ret])
1361 Вызывает self.assertIn('(return)', result)
```

<a id="sym-2109923"></a>

## test_return_single_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1363 · function

```
test_return_single_value(self)
```

AST · строки 1363–1369

```
1364 Записывает в event значение _make_node_info('AddEvent|Foo')
1365 Записывает в ret значение _make_node_info('|ReturnNode')
1366 Записывает в ret.input_pins[1].value значение '42'
1367 Вызывает _wire_exec(event, 'then', ret)
1368 Записывает в result значение _run_decompiler([event, ret])
1369 Вызывает self.assertIn('(return', result)
```

<a id="sym-2109924"></a>

## _make_op_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1374 · function

```
str _make_op_graph(self, type_id: str)
```

AST · строки 1374–1382

```
1375 Записывает в event значение _make_node_info('AddEvent|Foo')
1376 Записывает в op_node значение _make_node_info(type_id)
1377 Записывает в op_node.input_pins[0].value значение '1'
1378 Записывает в op_node.input_pins[1].value значение '2'
1379 Записывает в printer значение _make_node_info('Development|PrintString')
1380 Вызывает _wire_exec(event, 'then', printer)
1381 Вызывает _wire_data(op_node, 'Result', printer, 'InString')
1382 Возвращает _run_decompiler([event, op_node, printer])
```

<a id="sym-2109925"></a>

## test_add_inlines_as_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1384 · function

```
test_add_inlines_as_expression(self)
```

AST · строки 1384–1386

```
1385 Записывает в result значение self._make_op_graph('Utilities|Operators|Add')
1386 Вызывает self.assertIn('(+', result)
```

<a id="sym-2109926"></a>

## test_and_inlines

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1388 · function

```
test_and_inlines(self)
```

AST · строки 1388–1390

```
1389 Записывает в result значение self._make_op_graph('Math|Boolean|ANDBoolean')
1390 Вызывает self.assertIn('(and', result)
```

<a id="sym-2109927"></a>

## test_not_inlines

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1392 · function

```
test_not_inlines(self)
```

AST · строки 1392–1400

```
1393 Записывает в event значение _make_node_info('AddEvent|Foo')
1394 Записывает в not_node значение _make_node_info('Math|Boolean|NOTBoolean')
1395 Записывает в not_node.input_pins[0].value значение 'true'
1396 Записывает в printer значение _make_node_info('Development|PrintString')
1397 Вызывает _wire_exec(event, 'then', printer)
1398 Вызывает _wire_data(not_node, 'Result', printer, 'InString')
1399 Записывает в result значение _run_decompiler([event, not_node, printer])
1400 Вызывает self.assertIn('(not', result)
```

<a id="sym-2109928"></a>

## test_self_ref_node_emits_self

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1402 · function

```
test_self_ref_node_emits_self(self)
```

AST · строки 1402–1415

```
1403 Операция — """Variables|Self-Reference (NodeInfo type_id) must decompile to the 'self' keyword."""
1404 Записывает в event значение _make_node_info('AddEvent|Foo')
1405 Записывает в self_node значение _FakeNodeInfo( type_id='Variables|Self-Reference', input_pins=[], output_pins=[_FakePin('self', 'Object Reference')], )
1410 Записывает в printer значение _make_node_info('Development|PrintString')
1411 Вызывает _wire_exec(event, 'then', printer)
1412 Вызывает _wire_data(self_node, 'self', printer, 'InString')
1413 Записывает в result значение _run_decompiler([event, self_node, printer])
1414 Вызывает self.assertIn(' self', result)
1415 Вызывает self.assertNotIn('Variables|Self-Reference', result)
```

<a id="sym-2109929"></a>

## test_break_vector_emits_dot_x

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1420 · function

```
test_break_vector_emits_dot_x(self)
```

AST · строки 1420–1428

```
1421 Записывает в event значение _make_node_info('AddEvent|Foo')
1422 Записывает в break_v значение _make_node_info('Math|Vector|BreakVector')
1423 Записывает в break_v.input_pins[0].value значение '0'
1424 Записывает в printer значение _make_node_info('Development|PrintString')
1425 Вызывает _wire_exec(event, 'then', printer)
1426 Вызывает _wire_data(break_v, 'X', printer, 'InString')
1427 Записывает в result значение _run_decompiler([event, break_v, printer])
1428 Вызывает self.assertIn('(.x', result)
```

<a id="sym-2109930"></a>

## test_break_rotator_pitch_emits_dot_pitch

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1430 · function

```
test_break_rotator_pitch_emits_dot_pitch(self)
```

AST · строки 1430–1438

```
1431 Записывает в event значение _make_node_info('AddEvent|Foo')
1432 Записывает в break_r значение _make_node_info('Math|Rotator|BreakRotator')
1433 Записывает в break_r.input_pins[0].value значение '0'
1434 Записывает в printer значение _make_node_info('Development|PrintString')
1435 Вызывает _wire_exec(event, 'then', printer)
1436 Вызывает _wire_data(break_r, 'Pitch', printer, 'InString')
1437 Записывает в result значение _run_decompiler([event, break_r, printer])
1438 Вызывает self.assertIn('(.pitch', result)
```

<a id="sym-2109931"></a>

## test_break_rotator_yaw_emits_dot_yaw

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1440 · function

```
test_break_rotator_yaw_emits_dot_yaw(self)
```

AST · строки 1440–1448

```
1441 Записывает в event значение _make_node_info('AddEvent|Foo')
1442 Записывает в break_r значение _make_node_info('Math|Rotator|BreakRotator')
1443 Записывает в break_r.input_pins[0].value значение '0'
1444 Записывает в printer значение _make_node_info('Development|PrintString')
1445 Вызывает _wire_exec(event, 'then', printer)
1446 Вызывает _wire_data(break_r, 'Yaw', printer, 'InString')
1447 Записывает в result значение _run_decompiler([event, break_r, printer])
1448 Вызывает self.assertIn('(.yaw', result)
```

<a id="sym-2109932"></a>

## test_break_transform_location

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1450 · function

```
test_break_transform_location(self)
```

AST · строки 1450–1458

```
1451 Записывает в event значение _make_node_info('AddEvent|Foo')
1452 Записывает в break_t значение _make_node_info('Math|Transform|BreakTransform')
1453 Записывает в break_t.input_pins[0].value значение '0'
1454 Записывает в printer значение _make_node_info('Development|PrintString')
1455 Вызывает _wire_exec(event, 'then', printer)
1456 Вызывает _wire_data(break_t, 'Location', printer, 'InString')
1457 Записывает в result значение _run_decompiler([event, break_t, printer])
1458 Вызывает self.assertIn('(.location', result)
```

<a id="sym-2109933"></a>

## test_unconnected_self_pin_not_emitted_as_zero

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1464 · function

```
test_unconnected_self_pin_not_emitted_as_zero(self)
```

AST · строки 1464–1495

```
1465 Операция — """GetActorLocation with implicit self should decompile without a trailing 0 argument."""
1466 Записывает в event значение _make_node_info('AddEvent|Foo')
1467 Записывает в pure значение _FakeNodeInfo( type_id='Transformation|GetActorLocation', input_pins=[_FakePin('self', 'Actor Object Reference', value='')], output_pins=[_FakePin('ReturnValue', 'Vector')], )
1472 Записывает в printer значение _make_node_info('Development|PrintString')
1473 Вызывает _wire_exec(event, 'then', printer)
1474 Вызывает _wire_data(pure, 'ReturnValue', printer, 'InString')
1476 Вложенное определение — def fake_get_node_type_pins(_graph, type_id):
1485 Записывает в nodes значение [event, pure, printer]
1486 Записывает в node_map значение {id(ni): ni for ni in nodes}
1487 Записывает в result значение blueprint_dsl.Decompiler( None, lambda n: node_map[id(n)], lambda _g: nodes, get_node_type_pins_fn=fake_get_node_type_pins, ).decompile()
1494 Вызывает self.assertIn('(Transformation|GetActorLocation)', result)
1495 Вызывает self.assertNotIn('(Transformation|GetActorLocation 0', result)
```

<a id="sym-2109934"></a>

## test_unconnected_self_pin_not_emitted_as_zero::fake_get_node_type_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1476 · function

```
test_unconnected_self_pin_not_emitted_as_zero::fake_get_node_type_pins(_graph, type_id)
```

AST · строки 1476–1483

```
1477 Если type_id == 'Transformation|GetActorLocation'
1478   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('self', 'Actor Object Reference', value='')], output_pins=[_FakePin('ReturnValue', 'Vector')], )
1483 Возвращает _FakeNodeInfo(type_id=type_id, input_pins=[], output_pins=[])
```

<a id="sym-2109935"></a>

## test_single_arg_matching_default_is_kept

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1497 · function

```
test_single_arg_matching_default_is_kept(self)
```

AST · строки 1497–1525

```
1498 Операция — """A setter with one arg equal to the schema default must still emit that arg."""
1499 Записывает в event значение _make_node_info('AddEvent|Foo')
1500 Записывает в setter значение _FakeNodeInfo( type_id='Variables|Default|SetScore', input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('New Value', 'int', value='0')], output_pins=[_FakePin('then', _EXEC_TYPE)], )
1505 Вызывает _wire_exec(event, 'then', setter)
1507 Вложенное определение — def fake_get_node_type_pins(_graph, type_id):
1516 Записывает в nodes значение [event, setter]
1517 Записывает в node_map значение {id(ni): ni for ni in nodes}
1518 Записывает в result значение blueprint_dsl.Decompiler( None, lambda n: node_map[id(n)], lambda _g: nodes, get_node_type_pins_fn=fake_get_node_type_pins, ).decompile()
1525 Вызывает self.assertIn('(Variables|Default|SetScore 0)', result)
```

<a id="sym-2109936"></a>

## test_single_arg_matching_default_is_kept::fake_get_node_type_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1507 · function

```
test_single_arg_matching_default_is_kept::fake_get_node_type_pins(_graph, type_id)
```

AST · строки 1507–1514

```
1508 Если type_id == 'Variables|Default|SetScore'
1509   Возвращает _FakeNodeInfo( type_id=type_id, input_pins=[_FakePin('execute', _EXEC_TYPE), _FakePin('New Value', 'int', value='0')], output_pins=[_FakePin('then', _EXEC_TYPE)], )
1514 Возвращает _FakeNodeInfo(type_id=type_id, input_pins=[], output_pins=[])
```

<a id="sym-2109937"></a>

## test_event_header

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1530 · function

```
test_event_header(self)
```

AST · строки 1530–1533

```
1531 Записывает в event значение _make_node_info('AddEvent|EventBeginPlay')
1532 Записывает в result значение _run_decompiler([event])
1533 Вызывает self.assertIn('(event EventBeginPlay', result)
```

<a id="sym-2109938"></a>

## test_custom_event_header_preserves_custom_prefix

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1535 · function

```
test_custom_event_header_preserves_custom_prefix(self)
```

AST · строки 1535–1538

```
1536 Записывает в event значение _make_node_info('AddEvent|Custom|OnDamageTaken')
1537 Записывает в result значение _run_decompiler([event])
1538 Вызывает self.assertIn('(event Custom|OnDamageTaken', result)
```

<a id="sym-2109939"></a>

## test_fn_header_with_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1540 · function

```
test_fn_header_with_params(self)
```

AST · строки 1540–1549

```
1541 Записывает в fn_entry значение _make_node_info('|DoubleIt')
1542 Записывает в fn_entry.type_id значение '|DoubleIt'
1543 Записывает в fn_entry.input_pins значение []
1544 Записывает в fn_entry.output_pins значение [ _FakePin('then', _EXEC_TYPE), _FakePin('Value', 'float'), ]
1548 Записывает в result значение _run_decompiler([fn_entry])
1549 Вызывает self.assertIn('(fn DoubleIt (Value)', result)
```

<a id="sym-2109940"></a>

## test_multigate_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1554 · function

```
test_multigate_raises(self)
```

AST · строки 1554–1559

```
1555 Записывает в event значение _make_node_info('AddEvent|Foo')
1556 Записывает в mg значение _make_node_info('Utilities|FlowControl|MultiGate')
1557 Вызывает _wire_exec(event, 'then', mg)
1558 В контексте — with self.assertRaises(RuntimeError)
1559   Вызывает _run_decompiler([event, mg])
```

<a id="sym-2109941"></a>

## test_bool_true

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1568 · function

```
test_bool_true(self)
```

AST · строки 1568–1569

```
1569 Вызывает self.assertEqual(blueprint_dsl._format_literal(True), 'true')
```

<a id="sym-2109942"></a>

## test_bool_false

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1571 · function

```
test_bool_false(self)
```

AST · строки 1571–1572

```
1572 Вызывает self.assertEqual(blueprint_dsl._format_literal(False), 'false')
```

<a id="sym-2109943"></a>

## test_int

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1574 · function

```
test_int(self)
```

AST · строки 1574–1575

```
1575 Вызывает self.assertEqual(blueprint_dsl._format_literal(42), '42')
```

<a id="sym-2109944"></a>

## test_float

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1577 · function

```
test_float(self)
```

AST · строки 1577–1578

```
1578 Вызывает self.assertEqual(blueprint_dsl._format_literal(3.14), '3.14')
```

<a id="sym-2109945"></a>

## test_string

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1580 · function

```
test_string(self)
```

AST · строки 1580–1581

```
1581 Вызывает self.assertEqual(blueprint_dsl._format_literal('hello'), 'hello')
```

<a id="sym-2109946"></a>

## test_bool_formats

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1586 · function

```
test_bool_formats(self)
```

AST · строки 1586–1589

```
1587 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('true', 'bool'), 'true')
1588 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('false', 'bool'), 'false')
1589 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('True', 'bool'), 'true')
```

<a id="sym-2109947"></a>

## test_bool_boolean_type_id

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1591 · function

```
test_bool_boolean_type_id(self)
```

AST · строки 1591–1593

```
1592 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('true', 'Boolean'), 'true')
1593 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('false', 'Boolean'), 'false')
```

<a id="sym-2109948"></a>

## test_string_like_types_are_quoted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1595 · function

```
test_string_like_types_are_quoted(self)
```

AST · строки 1595–1602

```
1596 Цикл — for type_id, val in ( ('string', 'hi'), ('String (by ref)', 'alpha'), ('Name', 'MyName'), ('Text', 'hello'), )
1602   Вызывает self.assertEqual(blueprint_dsl._format_pin_default(val, type_id), f'"{val}"')
```

<a id="sym-2109949"></a>

## test_numeric_passthrough

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1604 · function

```
test_numeric_passthrough(self)
```

AST · строки 1604–1605

```
1605 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('3.14', 'float'), '3.14')
```

<a id="sym-2109950"></a>

## test_integer_passthrough

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1607 · function

```
test_integer_passthrough(self)
```

AST · строки 1607–1608

```
1608 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('42', 'int'), '42')
```

<a id="sym-2109951"></a>

## test_empty_numeric_fallback

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1610 · function

```
test_empty_numeric_fallback(self)
```

AST · строки 1610–1611

```
1611 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('', 'float'), '0')
```

<a id="sym-2109952"></a>

## test_enum_value_quoted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1613 · function

```
test_enum_value_quoted(self)
```

AST · строки 1613–1614

```
1614 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('AlwaysSpawn', 'ESpawnActorCollisionHandlingMethod'), '"AlwaysSpawn"')
```

<a id="sym-2109953"></a>

## test_class_path_quoted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1616 · function

```
test_class_path_quoted(self)
```

AST · строки 1616–1617

```
1617 Вызывает self.assertEqual(blueprint_dsl._format_pin_default('/Script/Engine.StaticMeshActor', 'object'), '"/Script/Engine.StaticMeshActor"')
```

<a id="sym-2109954"></a>

## test_switch_emits_switch_keyword

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1623 · function

```
test_switch_emits_switch_keyword(self)
```

AST · строки 1623–1631

```
1624 Записывает в event значение _make_node_info('AddEvent|Foo')
1625 Записывает в sw значение _make_node_info('Utilities|FlowControl|Switch|SwitchonInt')
1626 Записывает в sw.input_pins[1].value значение '0'
1627 Записывает в case0 значение _make_node_info('Development|PrintString')
1628 Вызывает _wire_exec(event, 'then', sw)
1629 Вызывает _wire_exec(sw, '0', case0)
1630 Записывает в result значение _run_decompiler([event, sw, case0])
1631 Вызывает self.assertIn('switch', result)
```

<a id="sym-2109955"></a>

## test_switch_emits_node_type_and_cases

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1633 · function

```
test_switch_emits_node_type_and_cases(self)
```

AST · строки 1633–1645

```
1634 Записывает в event значение _make_node_info('AddEvent|Foo')
1635 Записывает в sw значение _make_node_info('Utilities|FlowControl|Switch|SwitchonInt')
1636 Записывает в sw.input_pins[1].value значение '0'
1637 Записывает в case0 значение _make_node_info('Development|PrintString')
1638 Записывает в case1 значение _make_node_info('Development|PrintString')
1639 Вызывает _wire_exec(event, 'then', sw)
1640 Вызывает _wire_exec(sw, '0', case0)
1641 Вызывает _wire_exec(sw, '1', case1)
1642 Записывает в result значение _run_decompiler([event, sw, case0, case1])
1643 Вызывает self.assertIn('Utilities|FlowControl|Switch|SwitchonInt', result)
1644 Вызывает self.assertIn('(:0', result)
1645 Вызывает self.assertIn('(:1', result)
```

<a id="sym-2109956"></a>

## test_switch_default_case

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1647 · function

```
test_switch_default_case(self)
```

AST · строки 1647–1655

```
1648 Записывает в event значение _make_node_info('AddEvent|Foo')
1649 Записывает в sw значение _make_node_info('Utilities|FlowControl|Switch|SwitchonInt')
1650 Записывает в sw.input_pins[1].value значение '0'
1651 Записывает в default значение _make_node_info('Development|PrintString')
1652 Вызывает _wire_exec(event, 'then', sw)
1653 Вызывает _wire_exec(sw, 'Default', default)
1654 Записывает в result значение _run_decompiler([event, sw, default])
1655 Вызывает self.assertIn('(:Default', result)
```

<a id="sym-2109957"></a>

## test_switch_parentheses_balanced

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1657 · function

```
test_switch_parentheses_balanced(self)
```

AST · строки 1657–1669

```
1658 Записывает в event значение _make_node_info('AddEvent|Foo')
1659 Записывает в sw значение _make_node_info('Utilities|FlowControl|Switch|SwitchonInt')
1660 Записывает в sw.input_pins[1].value значение '0'
1661 Записывает в case0 значение _make_node_info('Development|PrintString')
1662 Записывает в case1 значение _make_node_info('Development|PrintString')
1663 Записывает в default значение _make_node_info('Development|PrintString')
1664 Вызывает _wire_exec(event, 'then', sw)
1665 Вызывает _wire_exec(sw, '0', case0)
1666 Вызывает _wire_exec(sw, '1', case1)
1667 Вызывает _wire_exec(sw, 'Default', default)
1668 Записывает в result значение _run_decompiler([event, sw, case0, case1, default])
1669 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109958"></a>

## test_quoted_exec_continuation_wires_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1675 · function

```
test_quoted_exec_continuation_wires_node(self)
```

AST · строки 1675–1685

```
1676 Вызывает self._run( '(event Foo\n' '  (Utilities|IsValid\n' '    (:"Is Valid"\n' '      (Development|PrintString "ok"))\n' '    (:"Is Not Valid"\n' '      (Development|PrintString "nil"))))' )
1684 Вызывает self.assertIn('Utilities|IsValid', self._created_types())
1685 Вызывает self.assertEqual(self._created_types().count('Development|PrintString'), 2)
```

<a id="sym-2109959"></a>

## test_quoted_keyword_data_arg

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1687 · function

```
test_quoted_keyword_data_arg(self)
```

AST · строки 1687–1691

```
1689 Вызывает self._run('(event Foo (Development|PrintString :"InString" "hello"))')
1690 Записывает в values значение [str(v) for _, v in self._pin_values]
1691 Вызывает self.assertIn('hello', values)
```

<a id="sym-2109960"></a>

## test_quoted_exec_unknown_pin_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1693 · function

```
test_quoted_exec_unknown_pin_raises(self)
```

AST · строки 1693–1699

```
1694 В контексте — with self.assertRaises(RuntimeError)
1695   Вызывает self._run( '(event Foo\n' '  (Utilities|IsValid\n' '    (:"No Such Pin")))' )
```

<a id="sym-2109961"></a>

## test_space_in_exec_pin_name_is_quoted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1705 · function

```
test_space_in_exec_pin_name_is_quoted(self)
```

AST · строки 1705–1712

```
1706 Записывает в event значение _make_node_info('AddEvent|Foo')
1707 Записывает в node значение _make_node_info('Utilities|IsValid')
1708 Записывает в on_valid значение _make_node_info('Development|PrintString')
1709 Вызывает _wire_exec(event, 'then', node)
1710 Вызывает _wire_exec(node, 'Is Valid', on_valid)
1711 Записывает в result значение _run_decompiler([event, node, on_valid])
1712 Вызывает self.assertIn('(:"Is Valid"', result)
```

<a id="sym-2109962"></a>

## test_quoted_pin_name_parentheses_balanced

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1714 · function

```
test_quoted_pin_name_parentheses_balanced(self)
```

AST · строки 1714–1723

```
1715 Записывает в event значение _make_node_info('AddEvent|Foo')
1716 Записывает в node значение _make_node_info('Utilities|IsValid')
1717 Записывает в on_valid значение _make_node_info('Development|PrintString')
1718 Записывает в on_invalid значение _make_node_info('Development|PrintString')
1719 Вызывает _wire_exec(event, 'then', node)
1720 Вызывает _wire_exec(node, 'Is Valid', on_valid)
1721 Вызывает _wire_exec(node, 'Is Not Valid', on_invalid)
1722 Записывает в result значение _run_decompiler([event, node, on_valid, on_invalid])
1723 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109963"></a>

## test_simple_pin_name_not_quoted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1725 · function

```
test_simple_pin_name_not_quoted(self)
```

AST · строки 1725–1735

```
1726 Записывает в event значение _make_node_info('AddEvent|Foo')
1727 Записывает в task значение _make_node_info('Ability|Tasks|WaitDelay')
1728 Записывает в task.input_pins[1].value значение '1.0'
1729 Записывает в on_complete значение _make_node_info('Development|PrintString')
1730 Вызывает _wire_exec(event, 'then', task)
1731 Вызывает _wire_exec(task, 'OnComplete', on_complete)
1732 Записывает в result значение _run_decompiler([event, task, on_complete])
1734 Вызывает self.assertIn('(:OnComplete', result)
1735 Вызывает self.assertNotIn('(:"OnComplete"', result)
```

<a id="sym-2109964"></a>

## test_integer_string

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1740 · function

```
test_integer_string(self)
```

AST · строки 1740–1741

```
1741 Вызывает self.assertEqual(blueprint_dsl._increment_expr('4'), '5')
```

<a id="sym-2109965"></a>

## test_non_integer_wraps_in_add

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1743 · function

```
test_non_integer_wraps_in_add(self)
```

AST · строки 1743–1744

```
1744 Вызывает self.assertEqual(blueprint_dsl._increment_expr('n'), '(+ n 1)')
```

<a id="sym-2109966"></a>

## test_multi_exec_creates_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1754 · function

```
test_multi_exec_creates_node(self)
```

AST · строки 1754–1756

```
1755 Вызывает self._run('(event Foo (Ability|Tasks|WaitDelay 2.0 (:OnWait) (:OnComplete)))')
1756 Вызывает self.assertIn('Ability|Tasks|WaitDelay', self._created_types())
```

<a id="sym-2109967"></a>

## test_multi_exec_wires_continuation_bodies

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1758 · function

```
test_multi_exec_wires_continuation_bodies(self)
```

AST · строки 1758–1770

```
1759 Вызывает self._run( '(event Foo\n' '  (Ability|Tasks|WaitDelay 2.0\n' '    (:OnWait\n' '      (Development|PrintString "waiting"))\n' '    (:OnComplete\n' '      (Development|PrintString "done"))))' )
1767 Записывает в types значение self._created_types()
1768 Вызывает self.assertIn('Ability|Tasks|WaitDelay', types)
1770 Вызывает self.assertEqual(types.count('Development|PrintString'), 2)
```

<a id="sym-2109968"></a>

## test_multi_exec_terminates_enclosing_exec

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1772 · function

```
test_multi_exec_terminates_enclosing_exec(self)
```

AST · строки 1772–1781

```
1774 В контексте — with self.assertRaises(RuntimeError)
1775   Вызывает self._run( '(event Foo\n' '  (Ability|Tasks|WaitDelay 2.0\n' '    (:OnWait)\n' '    (:OnComplete))\n' '  (Development|PrintString "unreachable"))' )
```

<a id="sym-2109969"></a>

## test_multi_exec_unknown_pin_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1783 · function

```
test_multi_exec_unknown_pin_raises(self)
```

AST · строки 1783–1789

```
1784 В контексте — with self.assertRaises(RuntimeError)
1785   Вызывает self._run( '(event Foo\n' '  (Ability|Tasks|WaitDelay 2.0\n' '    (:BadPin)))' )
```

<a id="sym-2109970"></a>

## test_multi_exec_positional_arg_after_continuation_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1791 · function

```
test_multi_exec_positional_arg_after_continuation_raises(self)
```

AST · строки 1791–1798

```
1792 В контексте — with self.assertRaises(RuntimeError)
1793   Вызывает self._run( '(event Foo\n' '  (Ability|Tasks|WaitDelay\n' '    (:OnWait)\n' '    2.0))' # positional arg after exec continuation )
```

<a id="sym-2109971"></a>

## test_multi_exec_many_continuations

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1800 · function

```
test_multi_exec_many_continuations(self)
```

AST · строки 1800–1810

```
1801 Вызывает self._run( '(event Foo\n' '  (Ability|Tasks|PlayMontage\n' '    (:OnCompleted   (Development|PrintString "a"))\n' '    (:OnBlendOut    (Development|PrintString "b"))\n' '    (:OnInterrupted (Development|PrintString "c"))))' )
1808 Записывает в types значение self._created_types()
1809 Вызывает self.assertIn('Ability|Tasks|PlayMontage', types)
1810 Вызывает self.assertEqual(types.count('Development|PrintString'), 3)
```

<a id="sym-2109972"></a>

## test_multi_exec_data_arg_still_wired

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1812 · function

```
test_multi_exec_data_arg_still_wired(self)
```

AST · строки 1812–1821

```
1813 Вызывает self._run( '(event Foo\n' '  (Ability|Tasks|WaitDelay 2.0\n' '    (:OnWait)\n' '    (:OnComplete)))' )
1820 Записывает в values значение [str(v) for _, v in self._pin_values]
1821 Вызывает self.assertIn('2.0', values)
```

<a id="sym-2109973"></a>

## test_multi_exec_emits_continuations

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1831 · function

```
test_multi_exec_emits_continuations(self)
```

AST · строки 1831–1847

```
1832 Записывает в event значение _make_node_info('AddEvent|Foo')
1833 Записывает в task значение _make_node_info('Ability|Tasks|WaitDelay')
1834 Записывает в task.input_pins[1].value значение '2.0'
1835 Записывает в on_wait значение _make_node_info('Development|PrintString')
1836 Записывает в on_wait.input_pins[1].value значение 'waiting'
1837 Записывает в on_complete значение _make_node_info('Development|PrintString')
1838 Записывает в on_complete.input_pins[1].value значение 'done'
1839 Вызывает _wire_exec(event, 'then', task)
1840 Вызывает _wire_exec(task, 'OnWait', on_wait)
1841 Вызывает _wire_exec(task, 'OnComplete', on_complete)
1842 Записывает в result значение _run_decompiler([event, task, on_wait, on_complete])
1843 Вызывает self.assertIn('Ability|Tasks|WaitDelay', result)
1844 Вызывает self.assertIn('(:OnWait', result)
1845 Вызывает self.assertIn('(:OnComplete', result)
1846 Вызывает self.assertIn('"waiting"', result)
1847 Вызывает self.assertIn('"done"', result)
```

<a id="sym-2109974"></a>

## test_multi_exec_single_continuation

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1849 · function

```
test_multi_exec_single_continuation(self)
```

AST · строки 1849–1858

```
1850 Записывает в event значение _make_node_info('AddEvent|Foo')
1851 Записывает в task значение _make_node_info('Ability|Tasks|WaitDelay')
1852 Записывает в task.input_pins[1].value значение '1.0'
1853 Записывает в on_complete значение _make_node_info('Development|PrintString')
1854 Вызывает _wire_exec(event, 'then', task)
1855 Вызывает _wire_exec(task, 'OnComplete', on_complete)
1856 Записывает в result значение _run_decompiler([event, task, on_complete])
1857 Вызывает self.assertIn('Ability|Tasks|WaitDelay', result)
1858 Вызывает self.assertIn('(:OnComplete', result)
```

<a id="sym-2109975"></a>

## test_multi_exec_unconnected_continuations_not_emitted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1860 · function

```
test_multi_exec_unconnected_continuations_not_emitted(self)
```

AST · строки 1860–1869

```
1861 Записывает в event значение _make_node_info('AddEvent|Foo')
1862 Записывает в task значение _make_node_info('Ability|Tasks|WaitDelay')
1863 Записывает в task.input_pins[1].value значение '1.0'
1865 Вызывает _wire_exec(event, 'then', task)
1866 Записывает в result значение _run_decompiler([event, task])
1868 Вызывает self.assertIn('Ability|Tasks|WaitDelay', result)
1869 Вызывает self.assertNotIn('(:On', result)
```

<a id="sym-2109976"></a>

## test_multi_exec_three_continuations

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1871 · function

```
test_multi_exec_three_continuations(self)
```

AST · строки 1871–1884

```
1872 Записывает в event значение _make_node_info('AddEvent|Foo')
1873 Записывает в task значение _make_node_info('Ability|Tasks|PlayMontage')
1874 Записывает в on_a значение _make_node_info('Development|PrintString')
1875 Записывает в on_b значение _make_node_info('Development|PrintString')
1876 Записывает в on_c значение _make_node_info('Development|PrintString')
1877 Вызывает _wire_exec(event, 'then', task)
1878 Вызывает _wire_exec(task, 'OnCompleted', on_a)
1879 Вызывает _wire_exec(task, 'OnBlendOut', on_b)
1880 Вызывает _wire_exec(task, 'OnInterrupted', on_c)
1881 Записывает в result значение _run_decompiler([event, task, on_a, on_b, on_c])
1882 Вызывает self.assertIn('(:OnCompleted', result)
1883 Вызывает self.assertIn('(:OnBlendOut', result)
1884 Вызывает self.assertIn('(:OnInterrupted', result)
```

<a id="sym-2109977"></a>

## test_multi_exec_parentheses_balanced

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1886 · function

```
test_multi_exec_parentheses_balanced(self)
```

AST · строки 1886–1896

```
1887 Операция — """Output must have balanced parentheses."""
1888 Записывает в event значение _make_node_info('AddEvent|Foo')
1889 Записывает в task значение _make_node_info('Ability|Tasks|WaitDelay')
1890 Записывает в on_wait значение _make_node_info('Development|PrintString')
1891 Записывает в on_complete значение _make_node_info('Development|PrintString')
1892 Вызывает _wire_exec(event, 'then', task)
1893 Вызывает _wire_exec(task, 'OnWait', on_wait)
1894 Вызывает _wire_exec(task, 'OnComplete', on_complete)
1895 Записывает в result значение _run_decompiler([event, task, on_wait, on_complete])
1896 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109978"></a>

## test_multi_exec_empty_continuations_balanced

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1898 · function

```
test_multi_exec_empty_continuations_balanced(self)
```

AST · строки 1898–1916

```
1899 Операция — """A non-last empty continuation must not produce extra closing parens.

    When multiple continuations point to the same node, the second and later
    visits produce empty cont_lines (node already visited). The non-last empty
    case (`:OnBlendOut` here) was the previously-broken path.
    """
1905 Записывает в event значение _make_node_info('AddEvent|Foo')
1906 Записывает в task значение _make_node_info('Ability|Tasks|PlayMontage')
1907 Записывает в end значение _make_node_info('Development|PrintString')
1908 Вызывает _wire_exec(event, 'then', task)
1912 Вызывает _wire_exec(task, 'OnCompleted', end)
1913 Вызывает _wire_exec(task, 'OnBlendOut', end)
1914 Вызывает _wire_exec(task, 'OnInterrupted', end)
1915 Записывает в result значение _run_decompiler([event, task, end])
1916 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109979"></a>

## test_break_in_range_loop_creates_for_loop_with_break

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1926 · function

```
test_break_in_range_loop_creates_for_loop_with_break(self)
```

AST · строки 1926–1935

```
1927 Вызывает self._run( '(event Foo\n' '  (for i (range 10)\n' '    (if (== i 5)\n' '      (break))))' )
1933 Записывает в types значение self._created_types()
1934 Вызывает self.assertIn('Utilities|FlowControl|ForLoopWithBreak', types)
1935 Вызывает self.assertNotIn('Utilities|FlowControl|ForLoop', types)
```

<a id="sym-2109980"></a>

## test_break_in_foreach_creates_for_each_with_break

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1937 · function

```
test_break_in_foreach_creates_for_each_with_break(self)
```

AST · строки 1937–1946

```
1938 Вызывает self._run( '(event Foo\n' '  (for elem (Variables|Default|GetMyArray)\n' '    (if true\n' '      (break))))' )
1944 Записывает в types значение self._created_types()
1945 Вызывает self.assertIn('Utilities|Array|ForEachLoopWithBreak', types)
1946 Вызывает self.assertNotIn('Utilities|Array|ForEachLoop', types)
```

<a id="sym-2109981"></a>

## test_no_break_uses_regular_for_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1948 · function

```
test_no_break_uses_regular_for_loop(self)
```

AST · строки 1948–1956

```
1949 Вызывает self._run( '(event Foo\n' '  (for i (range 10)\n' '    (Development|PrintString "hi")))' )
1954 Записывает в types значение self._created_types()
1955 Вызывает self.assertIn('Utilities|FlowControl|ForLoop', types)
1956 Вызывает self.assertNotIn('Utilities|FlowControl|ForLoopWithBreak', types)
```

<a id="sym-2109982"></a>

## test_break_outside_loop_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1958 · function

```
test_break_outside_loop_raises(self)
```

AST · строки 1958–1960

```
1959 В контексте — with self.assertRaises(RuntimeError)
1960   Вызывает self._run('(event Foo\n  (break))')
```

<a id="sym-2109983"></a>

## test_nested_loop_break_does_not_infect_outer_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1962 · function

```
test_nested_loop_break_does_not_infect_outer_loop(self)
```

AST · строки 1962–1978

```
1963 Операция — """Break in the inner loop must not cause the outer loop to use ForLoopWithBreak."""
1964 Вызывает self._run( '(event Foo\n' '  (for i (range 10)\n' '    (for j (range 10)\n' '      (if true\n' '        (break)))))' )
1971 Записывает в types значение self._created_types()
1972 Вызывает self.assertIn('Utilities|FlowControl|ForLoop', types)
1973 Вызывает self.assertIn('Utilities|FlowControl|ForLoopWithBreak', types)
1975 Вызывает self.assertLess( types.index('Utilities|FlowControl|ForLoop'), types.index('Utilities|FlowControl|ForLoopWithBreak'), )
```

<a id="sym-2109984"></a>

## _make_for_loop_with_break_result

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1988 · function

```
str _make_for_loop_with_break_result(self)
```

AST · строки 1988–1997

```
1989 Записывает в event значение _make_node_info('AddEvent|Foo')
1990 Записывает в loop значение _make_node_info('Utilities|FlowControl|ForLoopWithBreak')
1991 Записывает в next(p for p in loop.input_pins if p.name == 'FirstIndex').value значение '0'
1992 Записывает в next(p for p in loop.input_pins if p.name == 'LastIndex').value значение '4'
1993 Записывает в body значение _make_node_info('Development|PrintString')
1994 Вызывает _wire_exec(event, 'then', loop)
1995 Вызывает _wire_exec(loop, 'LoopBody', body)
1996 Вызывает _wire_exec(body, 'then', loop, 'Break')
1997 Возвращает _run_decompiler([event, loop, body])
```

<a id="sym-2109985"></a>

## test_for_loop_with_break_emits_break

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 1999 · function

```
test_for_loop_with_break_emits_break(self)
```

AST · строки 1999–2003

```
2000 Записывает в result значение self._make_for_loop_with_break_result()
2001 Вызывает self.assertIn('(break)', result)
2002 Вызывает self.assertIn('(for', result)
2003 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109986"></a>

## test_for_each_with_break_emits_break

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2005 · function

```
test_for_each_with_break_emits_break(self)
```

AST · строки 2005–2014

```
2006 Записывает в event значение _make_node_info('AddEvent|Foo')
2007 Записывает в loop значение _make_node_info('Utilities|FlowControl|ForEachLoopWithBreak')
2008 Записывает в body значение _make_node_info('Development|PrintString')
2009 Вызывает _wire_exec(event, 'then', loop)
2010 Вызывает _wire_exec(loop, 'LoopBody', body)
2011 Вызывает _wire_exec(body, 'then', loop, 'Break')
2012 Записывает в result значение _run_decompiler([event, loop, body])
2013 Вызывает self.assertIn('(break)', result)
2014 Вызывает self.assertIn('(for', result)
```

<a id="sym-2109987"></a>

## test_elif_creates_two_branch_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2024 · function

```
test_elif_creates_two_branch_nodes(self)
```

AST · строки 2024–2033

```
2025 Вызывает self._run( '(event Foo\n' '  (if (== 1 1)\n' '    (Development|PrintString "a")\n' '    (elif (== 2 2)\n' '      (Development|PrintString "b"))))' )
2032 Записывает в types значение self._created_types()
2033 Вызывает self.assertEqual(types.count('Utilities|FlowControl|Branch'), 2)
```

<a id="sym-2109988"></a>

## test_elif_chain_three_branches

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2035 · function

```
test_elif_chain_three_branches(self)
```

AST · строки 2035–2046

```
2036 Вызывает self._run( '(event Foo\n' '  (if (== 1 1)\n' '    (Development|PrintString "a")\n' '    (elif (== 2 2)\n' '      (Development|PrintString "b")\n' '      (elif (== 3 3)\n' '        (Development|PrintString "c")))))' )
2045 Записывает в types значение self._created_types()
2046 Вызывает self.assertEqual(types.count('Utilities|FlowControl|Branch'), 3)
```

<a id="sym-2109989"></a>

## test_elif_with_else_creates_branch_with_else_body

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2048 · function

```
test_elif_with_else_creates_branch_with_else_body(self)
```

AST · строки 2048–2060

```
2049 Вызывает self._run( '(event Foo\n' '  (if (== 1 1)\n' '    (Development|PrintString "a")\n' '    (elif (== 2 2)\n' '      (Development|PrintString "b")\n' '      (else\n' '        (Development|PrintString "c")))))' )
2058 Записывает в types значение self._created_types()
2059 Вызывает self.assertEqual(types.count('Utilities|FlowControl|Branch'), 2)
2060 Вызывает self.assertEqual(types.count('Development|PrintString'), 3)
```

<a id="sym-2109990"></a>

## _make_if_elif

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2070 · function

```
_make_if_elif(self)
```

AST · строки 2070–2085

```
2071 Операция — """Build: event → Branch (if) → then_a; Branch.else → Branch (elif) → then_b."""
2072 Записывает в event значение _make_node_info('AddEvent|Foo')
2073 Записывает в branch_if значение _make_node_info('Utilities|FlowControl|Branch')
2074 Записывает в branch_if.input_pins[1].value значение 'true'
2075 Записывает в branch_elif значение _make_node_info('Utilities|FlowControl|Branch')
2076 Записывает в branch_elif.input_pins[1].value значение 'true'
2077 Записывает в then_a значение _make_node_info('Development|PrintString')
2078 Записывает в then_a.input_pins[1].value значение 'a'
2079 Записывает в then_b значение _make_node_info('Development|PrintString')
2080 Записывает в then_b.input_pins[1].value значение 'b'
2081 Вызывает _wire_exec(event, 'then', branch_if)
2082 Вызывает _wire_exec(branch_if, 'then', then_a)
2083 Вызывает _wire_exec(branch_if, 'else', branch_elif)
2084 Вызывает _wire_exec(branch_elif, 'then', then_b)
2085 Возвращает [event, branch_if, branch_elif, then_a, then_b]
```

<a id="sym-2109991"></a>

## test_elif_basic_chain

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2087 · function

```
test_elif_basic_chain(self)
```

AST · строки 2087–2092

```
2088 Операция — """A Branch→else→Branch emits elif (not bare else) with balanced parens."""
2089 Записывает в result значение _run_decompiler(self._make_if_elif())
2090 Вызывает self.assertIn('elif', result)
2091 Вызывает self.assertNotIn('(else', result)
2092 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109992"></a>

## test_elif_chain_three_branches_emits_two_elifs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2094 · function

```
test_elif_chain_three_branches_emits_two_elifs(self)
```

AST · строки 2094–2113

```
2095 Записывает в event значение _make_node_info('AddEvent|Foo')
2096 Записывает в br1 значение _make_node_info('Utilities|FlowControl|Branch')
2097 Записывает в br1.input_pins[1].value значение 'true'
2098 Записывает в br2 значение _make_node_info('Utilities|FlowControl|Branch')
2099 Записывает в br2.input_pins[1].value значение 'true'
2100 Записывает в br3 значение _make_node_info('Utilities|FlowControl|Branch')
2101 Записывает в br3.input_pins[1].value значение 'true'
2102 Записывает в a значение _make_node_info('Development|PrintString')
2103 Записывает в b значение _make_node_info('Development|PrintString')
2104 Записывает в c значение _make_node_info('Development|PrintString')
2105 Вызывает _wire_exec(event, 'then', br1)
2106 Вызывает _wire_exec(br1, 'then', a)
2107 Вызывает _wire_exec(br1, 'else', br2)
2108 Вызывает _wire_exec(br2, 'then', b)
2109 Вызывает _wire_exec(br2, 'else', br3)
2110 Вызывает _wire_exec(br3, 'then', c)
2111 Записывает в result значение _run_decompiler([event, br1, br2, br3, a, b, c])
2112 Вызывает self.assertEqual(result.count('elif'), 2)
2113 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109993"></a>

## test_elif_with_else_emits_else_clause

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2115 · function

```
test_elif_with_else_emits_else_clause(self)
```

AST · строки 2115–2132

```
2116 Записывает в event значение _make_node_info('AddEvent|Foo')
2117 Записывает в br_if значение _make_node_info('Utilities|FlowControl|Branch')
2118 Записывает в br_if.input_pins[1].value значение 'true'
2119 Записывает в br_elif значение _make_node_info('Utilities|FlowControl|Branch')
2120 Записывает в br_elif.input_pins[1].value значение 'true'
2121 Записывает в then_a значение _make_node_info('Development|PrintString')
2122 Записывает в then_b значение _make_node_info('Development|PrintString')
2123 Записывает в else_c значение _make_node_info('Development|PrintString')
2124 Вызывает _wire_exec(event, 'then', br_if)
2125 Вызывает _wire_exec(br_if, 'then', then_a)
2126 Вызывает _wire_exec(br_if, 'else', br_elif)
2127 Вызывает _wire_exec(br_elif, 'then', then_b)
2128 Вызывает _wire_exec(br_elif, 'else', else_c)
2129 Записывает в result значение _run_decompiler([event, br_if, br_elif, then_a, then_b, else_c])
2130 Вызывает self.assertIn('elif', result)
2131 Вызывает self.assertIn('(else', result)
2132 Вызывает self.assertEqual(result.count('('), result.count(')'))
```

<a id="sym-2109994"></a>

## test_switch_creates_named_switch_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2142 · function

```
test_switch_creates_named_switch_node(self)
```

AST · строки 2142–2150

```
2143 Вызывает self._run( '(event Foo\n' '  (switch Utilities|FlowControl|SwitchOnInt 0\n' '    (:0)\n' '    (:1)\n' '    (:Default)))' )
2150 Вызывает self.assertIn('Utilities|FlowControl|SwitchOnInt', self._created_types())
```

<a id="sym-2109995"></a>

## test_switch_string_variant_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2152 · function

```
test_switch_string_variant_raises(self)
```

AST · строки 2152–2159

```
2153 В контексте — with self.assertRaises(RuntimeError)
2154   Вызывает self._run( '(event Foo\n' '  (switch Utilities|FlowControl|SwitchOnString "hello"\n' '    (:0)\n' '    (:Default)))' )
```

<a id="sym-2109996"></a>

## test_switch_continuation_bodies_created

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2161 · function

```
test_switch_continuation_bodies_created(self)
```

AST · строки 2161–2171

```
2162 Вызывает self._run( '(event Foo\n' '  (switch Utilities|FlowControl|SwitchOnInt 0\n' '    (:0\n' '      (Development|PrintString "zero"))\n' '    (:Default\n' '      (Development|PrintString "other"))))' )
2170 Записывает в types значение self._created_types()
2171 Вызывает self.assertEqual(types.count('Development|PrintString'), 2)
```

<a id="sym-2109997"></a>

## test_switch_severs_enclosing_exec

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2173 · function

```
test_switch_severs_enclosing_exec(self)
```

AST · строки 2173–2181

```
2174 В контексте — with self.assertRaises(RuntimeError)
2175   Вызывает self._run( '(event Foo\n' '  (switch Utilities|FlowControl|SwitchOnInt 0\n' '    (:0)\n' '    (:Default))\n' '  (Development|PrintString "unreachable"))' )
```

<a id="sym-2109998"></a>

## test_switch_unknown_pin_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2183 · function

```
test_switch_unknown_pin_raises(self)
```

AST · строки 2183–2189

```
2184 В контексте — with self.assertRaises(RuntimeError)
2185   Вызывает self._run( '(event Foo\n' '  (switch Utilities|FlowControl|SwitchOnInt 0\n' '    (:BadPin)))' )
```

<a id="sym-2109999"></a>

## test_switch_missing_args_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2191 · function

```
test_switch_missing_args_raises(self)
```

AST · строки 2191–2193

```
2192 В контексте — with self.assertRaises(RuntimeError)
2193   Вызывает self._run('(event Foo\n  (switch Utilities|FlowControl|SwitchOnInt))')
```

<a id="sym-2110000"></a>

## test_inline_positional_arg

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2214 · function

```
test_inline_positional_arg(self)
```

AST · строки 2214–2219

```
2215 Вызывает self._run('(event Foo\n  (Development|PrintString (Math|Rotator|MakeRotator 0.0 1.0 0.0)))')
2216 Записывает в make значение self._node_of_type('Math|Rotator|MakeRotator')
2217 Записывает в call значение self._node_of_type('Development|PrintString')
2218 Вызывает self.assertCreatedBefore('Math|Rotator|MakeRotator', 'Development|PrintString')
2219 Вызывает self.assertConnected(self._data_out(make), self._data_in(call))
```

