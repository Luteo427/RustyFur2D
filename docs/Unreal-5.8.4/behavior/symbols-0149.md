# Записи 148001–149000

[По модулям](README.md) · [Предыдущий том](symbols-0148.md) · [Следующий том](symbols-0150.md)

<a id="sym-148001"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 99 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040702()
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [this]
100 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Foo->TestObject)
101 Вызывает Replicator_Foo->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Foo })
102 Вызывает Replicator_Foo->TestValuesWereNotReplicated(*this)
```

<a id="sym-148002"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 106 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040802()
```

Лямбда AST · строки 106–110

```
105 Захват лямбды — [this]
107 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_FooSubobject->TestObject)
108 Вызывает Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject })
109 Вызывает Replicator_FooSubobject->TestValuesWereNotReplicated(*this)
```

<a id="sym-148003"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 112 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040902()
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [this]
113 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Bar->TestObject)
114 Вызывает Replicator_Bar->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Bar })
115 Вызывает Replicator_Bar->TestValuesWereNotReplicated(*this)
```

<a id="sym-148004"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 120 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040602::__anonf2c748040a02()
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — [this]
121 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_BarSubobject->TestObject)
122 Вызывает Replicator_BarSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_BarSubobject })
123 Вызывает Replicator_BarSubobject->TestValuesWereReplicated(*this)
```

<a id="sym-148005"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 128 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02()
```

Лямбда AST · строки 128–169

```
127 Захват лямбды — [this]
129 Вызывает BeforeEach([this]() { bool bReceivedEvent = false; Sender->GetClientReplicationManager() .UnmuteObjects({ Replicator_Foo->TestObject }) .Next([this, &bReceivedEvent](FConcertReplication_ChangeMuteState_Response&& Response) { bReceivedEvent = true; TestTrue(TEXT("Unmute request successful"), Response.ErrorCode == EConcertReplicationMuteErrorCode::Accepted); }); TestTrue(TEXT("Mute response received"), bReceivedEvent); })
142 Вызывает It("Foo was replicated", [this]() { Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Foo->TestObject); Replicator_Foo->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Foo }); Replicator_Foo->TestValuesWereReplicated(*this); })
149 Вызывает It("FooSubobject was replicated", [this]() { Sender->GetBridgeMock().InjectAvailableObject(*Replicator_FooSubobject->TestObject); Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject }); Replicator_FooSubobject->TestValuesWereReplicated(*this); })
155 Вызывает It("Bar was not replicated", [this]() { Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Bar->TestObject); Replicator_Bar->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Bar }); Replicator_Bar->TestValuesWereNotReplicated(*this); })
163 Вызывает It("BarSubobject was replicated", [this]() { Sender->GetBridgeMock().InjectAvailableObject(*Replicator_BarSubobject->TestObject); Replicator_BarSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_BarSubobject }); Replicator_BarSubobject->TestValuesWereReplicated(*this); })
```

<a id="sym-148006"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 130 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040c02()
```

Лямбда AST · строки 130–140

```
129 Захват лямбды — [this]
131 Объявляет — bool bReceivedEvent = false;
132 Вызывает Sender->GetClientReplicationManager() .UnmuteObjects({ Replicator_Foo->TestObject }) .Next([this, &bReceivedEvent](FConcertReplication_ChangeMuteState_Response&& Response) { bReceivedEvent = true; TestTrue(TEXT("Unmute request successful"), Response.ErrorCode == EConcertReplicationMuteErrorCode::Accepted); })
139 Вызывает TestTrue(TEXT("Mute response received"), bReceivedEvent)
```

<a id="sym-148007"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040c02::__anonf2c748040d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 135 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040c02::__anonf2c748040d02(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 135–138

```
134 Захват лямбды — [this, &bReceivedEvent]
136 Записывает в bReceivedEvent значение true
137 Вызывает TestTrue(TEXT("Unmute request successful"), Response.ErrorCode == EConcertReplicationMuteErrorCode::Accepted)
```

<a id="sym-148008"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 143 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040e02()
```

Лямбда AST · строки 143–147

```
142 Захват лямбды — [this]
144 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Foo->TestObject)
145 Вызывает Replicator_Foo->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Foo })
146 Вызывает Replicator_Foo->TestValuesWereReplicated(*this)
```

<a id="sym-148009"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 150 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748040f02()
```

Лямбда AST · строки 150–154

```
149 Захват лямбды — [this]
151 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_FooSubobject->TestObject)
152 Вызывает Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject })
153 Вызывает Replicator_FooSubobject->TestValuesWereReplicated(*this)
```

<a id="sym-148010"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748041002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 156 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748041002()
```

Лямбда AST · строки 156–160

```
155 Захват лямбды — [this]
157 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Bar->TestObject)
158 Вызывает Replicator_Bar->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Bar })
159 Вызывает Replicator_Bar->TestValuesWereNotReplicated(*this)
```

<a id="sym-148011"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748041102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 164 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748040b02::__anonf2c748041102()
```

Лямбда AST · строки 164–168

```
163 Захват лямбды — [this]
165 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_BarSubobject->TestObject)
166 Вызывает Replicator_BarSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_BarSubobject })
167 Вызывает Replicator_BarSubobject->TestValuesWereReplicated(*this)
```

<a id="sym-148012"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 172 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041202()
```

Лямбда AST · строки 172–178

```
171 Захват лямбды — [this]
173 Вызывает Sender->GetClientReplicationManager().UnmuteObjects({ Replicator_Foo->TestObject }, EConcertReplicationMuteOption::OnlyObject)
175 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_FooSubobject->TestObject)
176 Вызывает Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject })
177 Вызывает Replicator_FooSubobject->TestValuesWereReplicated(*this)
```

<a id="sym-148013"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 181 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302()
```

Лямбда AST · строки 181–202

```
180 Захват лямбды — [this]
182 Вызывает BeforeEach([this]() { const FConcertReplication_ChangeStream_Request Request { .StreamsToRemove = { StreamId_Foo } }; Sender->GetClientReplicationManager().ChangeStream(Request); Sender->GetBridgeMock().InjectAvailableObject(*Replicator_FooSubobject->TestObject); })
189 Вызывает It("Don't replicate: subobject stays implicitly muted", [this]() { Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject }); Replicator_FooSubobject->TestValuesWereNotReplicated(*this); })
195 Вызывает It("Replicate: Explicitly unmuting parent still unmutes children", [this]() { Sender->GetClientReplicationManager().UnmuteObjects({ Replicator_Foo->TestObject }); Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject }); Replicator_FooSubobject->TestValuesWereReplicated(*this); })
```

<a id="sym-148014"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302::__anonf2c748041402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 183 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302::__anonf2c748041402()
```

Лямбда AST · строки 183–187

```
182 Захват лямбды — [this]
184 Объявляет — const FConcertReplication_ChangeStream_Request Request { .StreamsToRemove = { StreamId_Foo } };
185 Вызывает Sender->GetClientReplicationManager().ChangeStream(Request)
186 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_FooSubobject->TestObject)
```

<a id="sym-148015"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302::__anonf2c748041502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 190 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302::__anonf2c748041502()
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [this]
191 Вызывает Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject })
192 Вызывает Replicator_FooSubobject->TestValuesWereNotReplicated(*this)
```

<a id="sym-148016"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302::__anonf2c748041602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 196 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041302::__anonf2c748041602()
```

Лямбда AST · строки 196–201

```
195 Захват лямбды — [this]
197 Вызывает Sender->GetClientReplicationManager().UnmuteObjects({ Replicator_Foo->TestObject })
199 Вызывает Replicator_FooSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_FooSubobject })
200 Вызывает Replicator_FooSubobject->TestValuesWereReplicated(*this)
```

<a id="sym-148017"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 205 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702()
```

Лямбда AST · строки 205–236

```
204 Захват лямбды — [this]
206 Вызывает BeforeEach([this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); ReplicationManager.MuteObjects({ Replicator_Bar->TestObject }, EConcertReplicationMuteOption::ObjectAndSubobjects); ReplicationManager.UnmuteObjects({ Replicator_BarSubobject->TestObject }, EConcertReplicationMuteOption::ObjectAndSubobjects); })
214 Вызывает It("Bar was not replicated", [this]() { Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Bar->TestObject); Replicator_Bar->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Bar }); Replicator_Bar->TestValuesWereNotReplicated(*this); })
222 Вызывает It("BarSubobject was replicated", [this]() { Sender->GetBridgeMock().InjectAvailableObject(*Replicator_BarSubobject->TestObject); Replicator_BarSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_BarSubobject }); Replicator_BarSubobject->TestValuesWereReplicated(*this); })
230 Вызывает It("BarNestedSubobject was replicated", [this]() { Sender->GetBridgeMock().InjectAvailableObject(*Replicator_BarNestedSubobject->TestObject); Replicator_BarNestedSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_BarNestedSubobject }); Replicator_BarNestedSubobject->TestValuesWereReplicated(*this); })
```

<a id="sym-148018"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 207 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041802()
```

Лямбда AST · строки 207–211

```
206 Захват лямбды — [this]
208 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
209 Вызывает ReplicationManager.MuteObjects({ Replicator_Bar->TestObject }, EConcertReplicationMuteOption::ObjectAndSubobjects)
210 Вызывает ReplicationManager.UnmuteObjects({ Replicator_BarSubobject->TestObject }, EConcertReplicationMuteOption::ObjectAndSubobjects)
```

<a id="sym-148019"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 215 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041902()
```

Лямбда AST · строки 215–219

```
214 Захват лямбды — [this]
216 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_Bar->TestObject)
217 Вызывает Replicator_Bar->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_Bar })
218 Вызывает Replicator_Bar->TestValuesWereNotReplicated(*this)
```

<a id="sym-148020"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 223 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041a02()
```

Лямбда AST · строки 223–227

```
222 Захват лямбды — [this]
224 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_BarSubobject->TestObject)
225 Вызывает Replicator_BarSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_BarSubobject })
226 Вызывает Replicator_BarSubobject->TestValuesWereReplicated(*this)
```

<a id="sym-148021"></a>

## UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/MutingReplication.spec.cpp, строка 231 · function

```
UE::ConcertSyncTests::Replication::FMutingReplicationSpec::Define::__anonf2c748040302::__anonf2c748041702::__anonf2c748041b02()
```

Лямбда AST · строки 231–235

```
230 Захват лямбды — [this]
232 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*Replicator_BarNestedSubobject->TestObject)
233 Вызывает Replicator_BarNestedSubobject->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { StreamId_BarNestedSubobject })
234 Вызывает Replicator_BarNestedSubobject->TestValuesWereReplicated(*this)
```

<a id="sym-148022"></a>

## UE::ConcertSyncTests::Replication::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 21 · prototype

```
UE::ConcertSyncTests::Replication::END_DEFINE_SPEC(FResetMuteStateSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148023"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 23 · function

```
void UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define()
```

AST · строки 23–195

```
25 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(TEXT("ObjectReplicator")); SecondObjectReplicator = MakeUnique<FObjectTestReplicator>(TEXT("SecondObjectReplicator")); Server = MakeUnique<FReplicationServer>(*this); Sender = &Server->ConnectClient(); Receiver = &Server->ConnectClient(); Sender->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId)); Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); Sender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }); Sender->GetClientReplicationManager().ChangeMuteState({ .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } }); // Needs to be known by server, so it can be muted Receiver->GetClientReplicationManager().ChangeStream({ .StreamsToAdd = { { SecondObjectReplicator->CreateStream(StreamId) } } }); })
41 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
47 Вызывает It("When EConcertReplicationMuteRequestFlags::ClearMuteState is specified and ObjectsToUnmute is non-empty, the request is rejected.", [this] { int32 EventCount = 0; Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToUnmute = { { ObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("Success"), Response.ErrorCode, EConcertReplicationMuteErrorCode::Rejected); return Response; }); TestEqual(TEXT("EventCount"), EventCount, 1); })
61 Вызывает Describe("When EConcertReplicationMuteRequestFlags::ResetMuteState is used on its own", [this] { const auto RunTest = [this]() { int32 EventCount = 0; TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestEqual(TEXT("EventCount"), EventCount, 1); return Future; }; It("The response contains sync control", [this, RunTest] { RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), NewState && *NewState); }); }); It("Server mute state is empty", [this, RunTest] { RunTest(); int32 EventCount = 0; Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("IsEmpty"), Response.IsEmpty()); }); TestEqual(TEXT("EventCount"), EventCount, 1); }); })
104 Вызывает Describe("When EConcertReplicationMuteRequestFlags::ResetMuteState is used and ObjectsToMute mutes the same object again", [this] { const auto RunTest = [this]() { int32 EventCount = 0; TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestEqual(TEXT("EventCount"), EventCount, 1); return Future; }; It("The response contains no sync control", [this, RunTest] { RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); }); It("Server mute state is set", [this, RunTest] { RunTest(); int32 EventCount = 0; Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); }); TestEqual(TEXT("EventCount"), EventCount, 1); }); })
149 Вызывает Describe("When EConcertReplicationMuteRequestFlags::ResetMuteState is used and ObjectsToMute mutes another object", [this] { const auto RunTest = [this]() { int32 EventCount = 0; TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToMute = { { SecondObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestEqual(TEXT("EventCount"), EventCount, 1); return Future; }; It("The response contains sync control", [this, RunTest] { RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), NewState && *NewState); }); }); It("Server mute state is set", [this, RunTest] { RunTest(); int32 EventCount = 0; Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(SecondObjectReplicator->TestObject)); }); TestEqual(TEXT("EventCount"), EventCount, 1); }); })
```

<a id="sym-148024"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 26 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350102
```

Лямбда AST · строки 26–40

```
25 Захват лямбды — [this]
27 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>(TEXT("ObjectReplicator"))
28 Записывает в SecondObjectReplicator значение MakeUnique<FObjectTestReplicator>(TEXT("SecondObjectReplicator"))
29 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
30 Записывает в Sender значение &Server->ConnectClient()
31 Записывает в Receiver значение &Server->ConnectClient()
33 Вызывает Sender->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId))
34 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
36 Вызывает Sender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject })
37 Вызывает Sender->GetClientReplicationManager().ChangeMuteState({ .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } })
39 Вызывает Receiver->GetClientReplicationManager().ChangeStream({ .StreamsToAdd = { { SecondObjectReplicator->CreateStream(StreamId) } } })
```

<a id="sym-148025"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 42 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350202
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — [this]
43 Вызывает Server.Reset()
44 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148026"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 48 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350302
```

Лямбда AST · строки 48–59

```
47 Захват лямбды — [this]
49 Объявляет — int32 EventCount = 0;
50 Вызывает Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToUnmute = { { ObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("Success"), Response.ErrorCode, EConcertReplicationMuteErrorCode::Rejected); return Response; })
58 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
```

<a id="sym-148027"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350302::__anonf44af9350402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 53 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350302::__anonf44af9350402(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 53–57

```
52 Захват лямбды — [this, &EventCount]
54 Операция — ++EventCount
55 Вызывает TestEqual(TEXT("Success"), Response.ErrorCode, EConcertReplicationMuteErrorCode::Rejected)
56 Возвращает Response
```

<a id="sym-148028"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 62 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502
```

Лямбда AST · строки 62–102

```
61 Захват лямбды — [this]
63 Объявляет — const auto RunTest = [this]() { int32 EventCount = 0; TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestEqual(TEXT("EventCount"), EventCount, 1); return Future; };
78 Вызывает It("The response contains sync control", [this, RunTest] { RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), NewState && *NewState); }); })
88 Вызывает It("Server mute state is empty", [this, RunTest] { RunTest(); int32 EventCount = 0; Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("IsEmpty"), Response.IsEmpty()); }); TestEqual(TEXT("EventCount"), EventCount, 1); })
```

<a id="sym-148029"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 64 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350602()
```

Лямбда AST · строки 64–76

```
63 Захват лямбды — [this]
65 Объявляет — int32 EventCount = 0;
66 Объявляет — TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; });
74 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
75 Возвращает Future
```

<a id="sym-148030"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350602::__anonf44af9350702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 69 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350602::__anonf44af9350702(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 69–73

```
68 Захват лямбды — [this, &EventCount]
70 Операция — ++EventCount
71 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
72 Возвращает Response
```

<a id="sym-148031"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 79 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350802
```

Лямбда AST · строки 79–87

```
78 Захват лямбды — [this, RunTest]
80 Вызывает RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), NewState && *NewState); })
```

<a id="sym-148032"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350802::__anonf44af9350902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 82 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350802::__anonf44af9350902(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [this]
83 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1)
84 Объявляет — const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject });
85 Вызывает TestTrue(TEXT("Has Sync Control"), NewState && *NewState)
```

<a id="sym-148033"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 89 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350a02
```

Лямбда AST · строки 89–101

```
88 Захват лямбды — [this, RunTest]
90 Вызывает RunTest()
92 Объявляет — int32 EventCount = 0;
93 Вызывает Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("IsEmpty"), Response.IsEmpty()); })
100 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
```

<a id="sym-148034"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350a02::__anonf44af9350b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 96 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350502::__anonf44af9350a02::__anonf44af9350b02(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [this, &EventCount]
97 Операция — ++EventCount
98 Вызывает TestTrue(TEXT("IsEmpty"), Response.IsEmpty())
```

<a id="sym-148035"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 105 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02
```

Лямбда AST · строки 105–147

```
104 Захват лямбды — [this]
106 Объявляет — const auto RunTest = [this]() { int32 EventCount = 0; TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestEqual(TEXT("EventCount"), EventCount, 1); return Future; };
121 Вызывает It("The response contains no sync control", [this, RunTest] { RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); })
129 Вызывает It("Server mute state is set", [this, RunTest] { RunTest(); int32 EventCount = 0; Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); }); TestEqual(TEXT("EventCount"), EventCount, 1); })
```

<a id="sym-148036"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 107 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350d02()
```

Лямбда AST · строки 107–119

```
106 Захват лямбды — [this]
108 Объявляет — int32 EventCount = 0;
109 Объявляет — TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; });
117 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
118 Возвращает Future
```

<a id="sym-148037"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350d02::__anonf44af9350e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 112 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350d02::__anonf44af9350e02(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [this, &EventCount]
113 Операция — ++EventCount
114 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
115 Возвращает Response
```

<a id="sym-148038"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 122 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350f02
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [this, RunTest]
123 Вызывает RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); })
```

<a id="sym-148039"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350f02::__anonf44af9351002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 125 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9350f02::__anonf44af9351002(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this]
126 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0)
```

<a id="sym-148040"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9351102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 130 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9351102
```

Лямбда AST · строки 130–146

```
129 Захват лямбды — [this, RunTest]
131 Вызывает RunTest()
133 Объявляет — int32 EventCount = 0;
134 Вызывает Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); })
145 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
```

<a id="sym-148041"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9351102::__anonf44af9351202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 137 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9350c02::__anonf44af9351102::__anonf44af9351202(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 137–144

```
136 Захват лямбды — [this, &EventCount]
138 Операция — ++EventCount
139 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1)
140 Вызывает TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0)
141 Вызывает TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0)
142 Вызывает TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0)
143 Вызывает TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject))
```

<a id="sym-148042"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 150 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302
```

Лямбда AST · строки 150–194

```
149 Захват лямбды — [this]
151 Объявляет — const auto RunTest = [this]() { int32 EventCount = 0; TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToMute = { { SecondObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestEqual(TEXT("EventCount"), EventCount, 1); return Future; };
166 Вызывает It("The response contains sync control", [this, RunTest] { RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), NewState && *NewState); }); })
176 Вызывает It("Server mute state is set", [this, RunTest] { RunTest(); int32 EventCount = 0; Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(SecondObjectReplicator->TestObject)); }); TestEqual(TEXT("EventCount"), EventCount, 1); })
```

<a id="sym-148043"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 152 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351402()
```

Лямбда AST · строки 152–164

```
151 Захват лямбды — [this]
153 Объявляет — int32 EventCount = 0;
154 Объявляет — TFuture<FConcertReplication_ChangeMuteState_Response> Future = Sender->GetClientReplicationManager() .ChangeMuteState({ .Flags = EConcertReplicationMuteRequestFlags::ClearMuteState, .ObjectsToMute = { { SecondObjectReplicator->TestObject, {} } } }) .Next([this, &EventCount](FConcertReplication_ChangeMuteState_Response&& Response) { ++EventCount; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; });
162 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
163 Возвращает Future
```

<a id="sym-148044"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351402::__anonf44af9351502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 157 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351402::__anonf44af9351502(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 157–161

```
156 Захват лямбды — [this, &EventCount]
158 Операция — ++EventCount
159 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
160 Возвращает Response
```

<a id="sym-148045"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 167 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351602
```

Лямбда AST · строки 167–175

```
166 Захват лямбды — [this, RunTest]
168 Вызывает RunTest() .Next([this](FConcertReplication_ChangeMuteState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), NewState && *NewState); })
```

<a id="sym-148046"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351602::__anonf44af9351702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 170 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351602::__anonf44af9351702(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [this]
171 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1)
172 Объявляет — const bool* NewState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject });
173 Вызывает TestTrue(TEXT("Has Sync Control"), NewState && *NewState)
```

<a id="sym-148047"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 177 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351802
```

Лямбда AST · строки 177–193

```
176 Захват лямбды — [this, RunTest]
178 Вызывает RunTest()
180 Объявляет — int32 EventCount = 0;
181 Вызывает Sender->GetClientReplicationManager() .QueryMuteState() .Next([this, &EventCount](FConcertReplication_QueryMuteState_Response&& Response) { ++EventCount; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(SecondObjectReplicator->TestObject)); })
192 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
```

<a id="sym-148048"></a>

## UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351802::__anonf44af9351902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Muting/ResetMuteState.spec.cpp, строка 184 · function

```
UE::ConcertSyncTests::Replication::FResetMuteStateSpec::Define::__anonf44af9351302::__anonf44af9351802::__anonf44af9351902(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 184–191

```
183 Захват лямбды — [this, &EventCount]
185 Операция — ++EventCount
186 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1)
187 Вызывает TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0)
188 Вызывает TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0)
189 Вызывает TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0)
190 Вызывает TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(SecondObjectReplicator->TestObject))
```

<a id="sym-148049"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 21 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FChangeClientEventSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148050"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 24 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define()
```

AST · строки 24–107

```
26 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); Client = &Server->ConnectClient(); Client->JoinReplication(); StreamData = ObjectReplicator->CreateStream(StreamId); })
35 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
41 Вызывает Describe("When client receives ChangeClientEvent", [this] { BeforeEach([this] { // This simulates the server sending to client - but it does not actually set any server state. // This would not actually happen in a real world use case. FConcertReplication_ChangeClientEvent Event; Event.ChangeData.StreamChange.StreamsToAdd.Add(StreamData); Event.ChangeData.AuthorityChange.TakeAuthority.Add({ ObjectReplicator->TestObject }, { { StreamId } }); Event.ChangeData.SyncControlChange.NewControlStates.Add({ StreamId, ObjectReplicator->TestObject }, true); Server->GetServerSessionMock()->SendCustomEvent(Event, Client->GetEndpointId(), EConcertMessageFlags::ReliableOrdered); }); It("Local client state is correct", [this] { const IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); const TArray<FConcertReplicationStream> Streams = ReplicationManager.GetRegisteredStreams(); if (Streams.Num() != 1) { AddError(TEXT("Expected 1 stream")); return; } TestEqual(TEXT("Stream content"), Streams[0], StreamData); const TMap<FSoftObjectPath, TSet<FGuid>> AuthorityObjects = ReplicationManager.GetClientOwnedObjects(); const TSet<FGuid>* AuthorityStreams = AuthorityObjects.Find(ObjectReplicator->TestObject); if (!AuthorityStreams) { AddError(TEXT("Expected authority")); return; } TestEqual(TEXT("AuthorityStreams.Num()"), AuthorityStreams->Num(), 1); TestTrue(TEXT("AuthorityStreams.Contains(StreamId)"), AuthorityStreams->Contains(StreamId)); TestEqual(TEXT("AuthorityObjects.Num()"), AuthorityObjects.Num(), 1); const TSet<FConcertObjectInStreamID> SyncControl = ReplicationManager.GetSyncControlledObjects(); TestEqual(TEXT("SyncControl.Num()"), SyncControl.Num(), 1); TestTrue(TEXT("SyncControl.Contains(TestObject)"), SyncControl.Contains({ StreamId, ObjectReplicator->TestObject })); }); It("Attempts to replicate", [this] { FReplicationClient& Receiver = Server->ConnectClient(); // Receiver won't actually receive anything because server will block it. Receiver.JoinReplicationAsListener({}); bool bSentDataToServer = false; Client->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver( *this, FObjectReplicationContext{ *Client, *Server, Receiver }, { StreamId }, [&bSentDataToServer](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { bSentDataToServer = true; }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { // The server is supposed to reject the data because our tests did not send the FConcertReplication_ChangeClientEvent through the replication system. AddError(TEXT("Server forwarded the replicated data!")); }); TestTrue(TEXT("Client attempted to replicate"), bSentDataToServer); ObjectReplicator->TestValuesWereNotReplicated(*this); }); })
```

<a id="sym-148051"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 27 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430102
```

Лямбда AST · строки 27–34

```
26 Захват лямбды — [this]
28 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
29 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
30 Записывает в Client значение &Server->ConnectClient()
32 Вызывает Client->JoinReplication()
33 Записывает в StreamData значение ObjectReplicator->CreateStream(StreamId)
```

<a id="sym-148052"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 36 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430202
```

Лямбда AST · строки 36–39

```
35 Захват лямбды — [this]
37 Вызывает Server.Reset()
38 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148053"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 42 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302
```

Лямбда AST · строки 42–106

```
41 Захват лямбды — [this]
43 Вызывает BeforeEach([this] { // This simulates the server sending to client - but it does not actually set any server state. // This would not actually happen in a real world use case. FConcertReplication_ChangeClientEvent Event; Event.ChangeData.StreamChange.StreamsToAdd.Add(StreamData); Event.ChangeData.AuthorityChange.TakeAuthority.Add({ ObjectReplicator->TestObject }, { { StreamId } }); Event.ChangeData.SyncControlChange.NewControlStates.Add({ StreamId, ObjectReplicator->TestObject }, true); Server->GetServerSessionMock()->SendCustomEvent(Event, Client->GetEndpointId(), EConcertMessageFlags::ReliableOrdered); })
54 Вызывает It("Local client state is correct", [this] { const IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); const TArray<FConcertReplicationStream> Streams = ReplicationManager.GetRegisteredStreams(); if (Streams.Num() != 1) { AddError(TEXT("Expected 1 stream")); return; } TestEqual(TEXT("Stream content"), Streams[0], StreamData); const TMap<FSoftObjectPath, TSet<FGuid>> AuthorityObjects = ReplicationManager.GetClientOwnedObjects(); const TSet<FGuid>* AuthorityStreams = AuthorityObjects.Find(ObjectReplicator->TestObject); if (!AuthorityStreams) { AddError(TEXT("Expected authority")); return; } TestEqual(TEXT("AuthorityStreams.Num()"), AuthorityStreams->Num(), 1); TestTrue(TEXT("AuthorityStreams.Contains(StreamId)"), AuthorityStreams->Contains(StreamId)); TestEqual(TEXT("AuthorityObjects.Num()"), AuthorityObjects.Num(), 1); const TSet<FConcertObjectInStreamID> SyncControl = ReplicationManager.GetSyncControlledObjects(); TestEqual(TEXT("SyncControl.Num()"), SyncControl.Num(), 1); TestTrue(TEXT("SyncControl.Contains(TestObject)"), SyncControl.Contains({ StreamId, ObjectReplicator->TestObject })); })
82 Вызывает It("Attempts to replicate", [this] { FReplicationClient& Receiver = Server->ConnectClient(); // Receiver won't actually receive anything because server will block it. Receiver.JoinReplicationAsListener({}); bool bSentDataToServer = false; Client->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver( *this, FObjectReplicationContext{ *Client, *Server, Receiver }, { StreamId }, [&bSentDataToServer](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { bSentDataToServer = true; }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { // The server is supposed to reject the data because our tests did not send the FConcertReplication_ChangeClientEvent through the replication system. AddError(TEXT("Server forwarded the replicated data!")); }); TestTrue(TEXT("Client attempted to replicate"), bSentDataToServer); ObjectReplicator->TestValuesWereNotReplicated(*this); })
```

<a id="sym-148054"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 44 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430402
```

Лямбда AST · строки 44–52

```
43 Захват лямбды — [this]
47 Объявляет — FConcertReplication_ChangeClientEvent Event;
48 Вызывает Event.ChangeData.StreamChange.StreamsToAdd.Add(StreamData)
49 Вызывает Event.ChangeData.AuthorityChange.TakeAuthority.Add({ ObjectReplicator->TestObject }, { { StreamId } })
50 Вызывает Event.ChangeData.SyncControlChange.NewControlStates.Add({ StreamId, ObjectReplicator->TestObject }, true)
51 Вызывает Server->GetServerSessionMock()->SendCustomEvent(Event, Client->GetEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-148055"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 55 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430502
```

Лямбда AST · строки 55–80

```
54 Захват лямбды — [this]
56 Объявляет — const IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
58 Объявляет — const TArray<FConcertReplicationStream> Streams = ReplicationManager.GetRegisteredStreams();
59 Если (Streams.Num() != 1)
61   Вызывает AddError(TEXT("Expected 1 stream"))
62   Завершает вызов без значения
64 Вызывает TestEqual(TEXT("Stream content"), Streams[0], StreamData)
66 Объявляет — const TMap<FSoftObjectPath, TSet<FGuid>> AuthorityObjects = ReplicationManager.GetClientOwnedObjects();
67 Объявляет — const TSet<FGuid>* AuthorityStreams = AuthorityObjects.Find(ObjectReplicator->TestObject);
68 Если (!AuthorityStreams)
70   Вызывает AddError(TEXT("Expected authority"))
71   Завершает вызов без значения
73 Вызывает TestEqual(TEXT("AuthorityStreams.Num()"), AuthorityStreams->Num(), 1)
74 Вызывает TestTrue(TEXT("AuthorityStreams.Contains(StreamId)"), AuthorityStreams->Contains(StreamId))
75 Вызывает TestEqual(TEXT("AuthorityObjects.Num()"), AuthorityObjects.Num(), 1)
77 Объявляет — const TSet<FConcertObjectInStreamID> SyncControl = ReplicationManager.GetSyncControlledObjects();
78 Вызывает TestEqual(TEXT("SyncControl.Num()"), SyncControl.Num(), 1)
79 Вызывает TestTrue(TEXT("SyncControl.Contains(TestObject)"), SyncControl.Contains({ StreamId, ObjectReplicator->TestObject }))
```

<a id="sym-148056"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 83 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430602
```

Лямбда AST · строки 83–105

```
82 Захват лямбды — [this]
84 Объявляет — FReplicationClient& Receiver = Server->ConnectClient();
86 Вызывает Receiver.JoinReplicationAsListener({})
88 Объявляет — bool bSentDataToServer = false;
89 Вызывает Client->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
90 Вызывает ObjectReplicator->SimulateSendObjectToReceiver( *this, FObjectReplicationContext{ *Client, *Server, Receiver }, { StreamId }, [&bSentDataToServer](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { bSentDataToServer = true; }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { // The server is supposed to reject the data because our tests did not send the FConcertReplication_ChangeClientEvent through the replication system. AddError(TEXT("Server forwarded the replicated data!")); })
103 Вызывает TestTrue(TEXT("Client attempted to replicate"), bSentDataToServer)
104 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148057"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430602::__anonef6e60430702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 95 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430602::__anonef6e60430702(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [&bSentDataToServer]
96 Записывает в bSentDataToServer значение true
```

<a id="sym-148058"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430602::__anonef6e60430802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/ChangeClientEvent.spec.cpp, строка 99 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FChangeClientEventSpec::Define::__anonef6e60430302::__anonef6e60430602::__anonef6e60430802(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [this]
101 Вызывает AddError(TEXT("Server forwarded the replicated data!"))
```

<a id="sym-148059"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 31 · function

```
FReplicationClient & UE::ConcertSyncTests::Replication::ChangeClients::ConnectClient()
```

Границы Ctags · строки 31–36

```
33 Объявляет — FReplicationClient& CreatedClient = Server->ConnectClient();
34 Вызывает SessionDatabase->SetEndpoint(CreatedClient.GetEndpointId(), { CreatedClient.GetClientInfo() })
35 Возвращает CreatedClient
```

<a id="sym-148060"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 37 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FPutStateActivitiesSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148061"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 40 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define()
```

AST · строки 40–96

```
42 Вызывает BeforeEach([this] { SessionDatabase = MakeUnique<FScopedSessionDatabase>(*this); const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; }; const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; }; ReplicationWorkspace = ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore); ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, ReplicationWorkspace.ToSharedRef()); Client = &ConnectClient(); Client->JoinReplication(ObjectReplicator->CreateSenderArgs()); })
60 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); SessionDatabase.Reset(); ReplicationWorkspace.Reset(); })
70 Вызывает It("No unexpected activities are produced", [this] { FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client->GetEndpointId(), { { ObjectReplicator->CreateStream(StreamId) } }); Request.NewAuthorityState.Add(Client->GetEndpointId(), { TArray{ FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); int32 EventCount = 0; Client->GetClientReplicationManager() .PutClientState(Request) .Next([this, &EventCount](FConcertReplication_PutState_Response&& Response) { ++EventCount; }); TestEqual(TEXT("EventCount"), EventCount, 1); TArray<FConcertSyncReplicationActivity> ActualActivities; ReplicationWorkspace->EnumerateReplicationActivities([&ActualActivities](const FConcertSyncReplicationActivity& Activity) { ActualActivities.Add(Activity); return EBreakBehavior::Continue; }); // This number might change in the future, if you change PutRequest to produce more activities yourself. Update this test accordingly in that case. TestEqual(TEXT("ActualActivities.Num()"), ActualActivities.Num(), 0); })
```

<a id="sym-148062"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 43 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0102
```

Лямбда AST · строки 43–59

```
42 Захват лямбды — [this]
44 Записывает в SessionDatabase значение MakeUnique<FScopedSessionDatabase>(*this)
45 Объявляет — const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; };
51 Объявляет — const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; };
52 Записывает в ReplicationWorkspace значение ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore)
54 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
55 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, ReplicationWorkspace.ToSharedRef())
56 Записывает в Client значение &ConnectClient()
58 Вызывает Client->JoinReplication(ObjectReplicator->CreateSenderArgs())
```

<a id="sym-148063"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0102::__anonda36616b0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 46 · function

```
TOptional<FConcertSessionClientInfo> UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0102::__anonda36616b0202(const FGuid& EndpointId)
```

Лямбда AST · строки 46–50

```
45 Захват лямбды — [this]
47 Объявляет — FConcertSessionClientInfo Info;
48 Объявляет — const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info);
49 Возвращает bFound ? Info : TOptional<FConcertSessionClientInfo>{}
```

<a id="sym-148064"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0102::__anonda36616b0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 51 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0102::__anonda36616b0302(const FGuid& EndpointId)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает false
```

<a id="sym-148065"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 61 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0402
```

Лямбда AST · строки 61–66

```
60 Захват лямбды — [this]
62 Вызывает Server.Reset()
63 Вызывает ObjectReplicator.Reset()
64 Вызывает SessionDatabase.Reset()
65 Вызывает ReplicationWorkspace.Reset()
```

<a id="sym-148066"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 71 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0502
```

Лямбда AST · строки 71–95

```
70 Захват лямбды — [this]
72 Объявляет — FConcertReplication_PutState_Request Request;
73 Вызывает Request.NewStreams.Add(Client->GetEndpointId(), { { ObjectReplicator->CreateStream(StreamId) } })
74 Вызывает Request.NewAuthorityState.Add(Client->GetEndpointId(), { TArray{ FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } })
75 Вызывает Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject)
77 Объявляет — int32 EventCount = 0;
78 Вызывает Client->GetClientReplicationManager() .PutClientState(Request) .Next([this, &EventCount](FConcertReplication_PutState_Response&& Response) { ++EventCount; })
84 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
86 Объявляет — TArray<FConcertSyncReplicationActivity> ActualActivities;
87 Вызывает ReplicationWorkspace->EnumerateReplicationActivities([&ActualActivities](const FConcertSyncReplicationActivity& Activity) { ActualActivities.Add(Activity); return EBreakBehavior::Continue; })
94 Вызывает TestEqual(TEXT("ActualActivities.Num()"), ActualActivities.Num(), 0)
```

<a id="sym-148067"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0502::__anonda36616b0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 81 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0502::__anonda36616b0602(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this, &EventCount]
82 Операция — ++EventCount
```

<a id="sym-148068"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0502::__anonda36616b0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateActivities.spec.cpp, строка 88 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateActivitiesSpec::Define::__anonda36616b0502::__anonda36616b0702(const FConcertSyncReplicationActivity& Activity)
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [&ActualActivities]
89 Вызывает ActualActivities.Add(Activity)
90 Возвращает EBreakBehavior::Continue
```

<a id="sym-148069"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 21 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FPutStateAndMuteSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148070"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 24 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define()
```

AST · строки 24–305

```
26 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); Sender = &Server->ConnectClient(); Receiver = &Server->ConnectClient(); Sender->JoinReplication(); Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); })
36 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
42 Вызывает Describe("When client adds stream and mutes it", [this] { const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Sender->GetEndpointId(), { { ObjectReplicator->CreateStream(StreamId) } }); Request.NewAuthorityState.Add(Sender->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject }); Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); TestTrue(TEXT("No sync control"), Response.SyncControl.IsEmpty()); return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; }; It("The response does not contain change for sync control", [this, RunTest] { RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty()); }); }); It("The client predicts losing sync control", [this, RunTest] { RunTest(); IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); TestEqual(TEXT("GetSyncControlledObjects().Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0); }); It("The object is globally muted", [this, RunTest] { RunTest(); Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); }); }); It("The object cannot be replicated", [this, RunTest] { RunTest(); Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); }); })
104 Вызывает Describe("When a client had sync control and mutes object using put state", [this] { const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }); ReplicationManager.TakeAuthorityOver({ { ObjectReplicator->TestObject } }); bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState({ .MuteChange = { .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } } }) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; }; It("The client predicts losing sync control", [this, RunTest] { RunTest(); IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); TestEqual(TEXT("GetSyncControlledObjects().Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0); }); It("The response does not contain change for sync control", [this, RunTest] { RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty()); }); }); It("The object is globally muted", [this, RunTest] { RunTest(); Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); }); }); It("The object cannot be replicated", [this, RunTest] { RunTest(); Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); }); })
163 Вызывает Describe("When client adds a stream and unmutes it", [this] { const auto RunTest = [this]() { // In order to mute an object, it must be known to the server. So we must create a dummy stream before the put request. IConcertClientReplicationManager& ReceiverManager = Receiver->GetClientReplicationManager(); ReceiverManager.ChangeStream({ .StreamsToAdd = { { ObjectReplicator->CreateStream(StreamId) }} }); ReceiverManager.MuteObjects({ ObjectReplicator->TestObject }); IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Sender->GetEndpointId(), { .Streams = { ObjectReplicator->CreateStream(StreamId) } }); Request.NewStreams.Add(Receiver->GetEndpointId(), {}); Request.NewAuthorityState.Add(Sender->GetEndpointId(), { .Objects = {{ StreamId, ObjectReplicator->TestObject }} }); Request.MuteChange.ObjectsToUnmute.Add(ObjectReplicator->TestObject); bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = SenderManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; }; It("The response contains sync control", [this, RunTest] { RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* SyncControlState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), SyncControlState && *SyncControlState); }); }); It("The client thinks it has sync control", [this, RunTest] { RunTest(); IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager(); TestEqual(TEXT("GetSyncControlledObjects().Num()"), SenderManager.GetSyncControlledObjects().Num(), 1); TestTrue(TEXT("GetSyncControlledObjects().Contains(TestObject)"), SenderManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject })); }); It("The object is not globally muted", [this, RunTest] { RunTest(); Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); }); }); It("The object can be replicated", [this, RunTest] { RunTest(); Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereReplicated(*this); }); })
231 Вызывает Describe("Client receives FConcertReplication_ChangeClientEvent", [this] { BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = {{ ObjectReplicator->CreateStream(StreamId) }} }); ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject }); ensureMsgf(ReplicationManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject }), TEXT("Test not set up correctly.")); }); It("When client loses sync control due to a mute change.", [this] { int32 EventCount = 0; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this, &EventCount](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1); const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has No Sync Control"), NewSyncControl && !*NewSyncControl); }); IConcertClientReplicationManager& ReplicationManager = Receiver->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); ReplicationManager.PutClientState(Request); TestEqual(TEXT("EventCount"), EventCount, 1); }); It("When client gains sync control due to a mute change.", [this] { int32 EventCount = 0; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this, &EventCount](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1); const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has No Sync Control"), NewSyncControl && *NewSyncControl); }); IConcertClientReplicationManager& ReplicationManager = Receiver->GetClientReplicationManager(); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); FConcertReplication_PutState_Request Request; Request.MuteChange.ObjectsToUnmute.Add(ObjectReplicator->TestObject); ReplicationManager.PutClientState(Request); TestEqual(TEXT("EventCount"), EventCount, 1); }); })
286 Вызывает It("When client is not affected by a mute change, it does not receive FConcertReplication_ChangeClientEvent.", [this] { Receiver->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { AddError(TEXT("Event was not expected")); }); FObjectTestReplicator BarReplicator; IConcertClientReplicationManager& ReceiverManager = Receiver->GetClientReplicationManager(); ReceiverManager.ChangeStream({ .StreamsToAdd = { BarReplicator.CreateStream(StreamId) } }); ReceiverManager.TakeAuthorityOver({ BarReplicator.TestObject }); IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Sender->GetEndpointId(), {{ ObjectReplicator->CreateStream(StreamId) }}); Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); SenderManager.PutClientState(Request); })
```

<a id="sym-148071"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 27 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40102
```

Лямбда AST · строки 27–35

```
26 Захват лямбды — [this]
28 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
29 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
30 Записывает в Sender значение &Server->ConnectClient()
31 Записывает в Receiver значение &Server->ConnectClient()
33 Вызывает Sender->JoinReplication()
34 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
```

<a id="sym-148072"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 37 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40202
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [this]
38 Вызывает Server.Reset()
39 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148073"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 43 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302
```

Лямбда AST · строки 43–102

```
42 Захват лямбды — [this]
44 Объявляет — const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Sender->GetEndpointId(), { { ObjectReplicator->CreateStream(StreamId) } }); Request.NewAuthorityState.Add(Sender->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject }); Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); TestTrue(TEXT("No sync control"), Response.SyncControl.IsEmpty()); return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; };
66 Вызывает It("The response does not contain change for sync control", [this, RunTest] { RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty()); }); })
73 Вызывает It("The client predicts losing sync control", [this, RunTest] { RunTest(); IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); TestEqual(TEXT("GetSyncControlledObjects().Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0); })
80 Вызывает It("The object is globally muted", [this, RunTest] { RunTest(); Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); }); })
94 Вызывает It("The object cannot be replicated", [this, RunTest] { RunTest(); Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); })
```

<a id="sym-148074"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 45 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40402()
```

Лямбда AST · строки 45–64

```
44 Захват лямбды — [this]
46 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
47 Объявляет — FConcertReplication_PutState_Request Request;
48 Вызывает Request.NewStreams.Add(Sender->GetEndpointId(), { { ObjectReplicator->CreateStream(StreamId) } })
49 Вызывает Request.NewAuthorityState.Add(Sender->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject })
50 Вызывает Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject)
52 Объявляет — bool bReceivedResponse = false;
53 Объявляет — TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); TestTrue(TEXT("No sync control"), Response.SyncControl.IsEmpty()); return Response; });
62 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
63 Возвращает Future
```

<a id="sym-148075"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40402::__anonaf4342c40502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 56 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40402::__anonaf4342c40502(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — [this, &bReceivedResponse]
57 Записывает в bReceivedResponse значение true
58 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
59 Вызывает TestTrue(TEXT("No sync control"), Response.SyncControl.IsEmpty())
60 Возвращает Response
```

<a id="sym-148076"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 67 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40602
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [this, RunTest]
68 Вызывает RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty()); })
```

<a id="sym-148077"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40602::__anonaf4342c40702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 69 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40602::__anonaf4342c40702(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Вызывает TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty())
```

<a id="sym-148078"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 74 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40802
```

Лямбда AST · строки 74–79

```
73 Захват лямбды — [this, RunTest]
75 Вызывает RunTest()
77 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
78 Вызывает TestEqual(TEXT("GetSyncControlledObjects().Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0)
```

<a id="sym-148079"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 81 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40902
```

Лямбда AST · строки 81–93

```
80 Захват лямбды — [this, RunTest]
82 Вызывает RunTest()
83 Вызывает Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); })
```

<a id="sym-148080"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40902::__anonaf4342c40a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 86 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40902::__anonaf4342c40a02(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 86–92

```
85 Захват лямбды — [this]
87 Вызывает TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject))
88 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1)
89 Вызывает TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0)
90 Вызывает TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0)
91 Вызывает TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0)
```

<a id="sym-148081"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 95 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40302::__anonaf4342c40b02
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — [this, RunTest]
96 Вызывает RunTest()
98 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
99 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId })
100 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148082"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 105 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02
```

Лямбда AST · строки 105–161

```
104 Захват лямбды — [this]
106 Объявляет — const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }); ReplicationManager.TakeAuthorityOver({ { ObjectReplicator->TestObject } }); bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState({ .MuteChange = { .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } } }) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; };
125 Вызывает It("The client predicts losing sync control", [this, RunTest] { RunTest(); IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); TestEqual(TEXT("GetSyncControlledObjects().Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0); })
132 Вызывает It("The response does not contain change for sync control", [this, RunTest] { RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty()); }); })
139 Вызывает It("The object is globally muted", [this, RunTest] { RunTest(); Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); }); })
153 Вызывает It("The object cannot be replicated", [this, RunTest] { RunTest(); Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); })
```

<a id="sym-148083"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c40d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 107 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c40d02()
```

Лямбда AST · строки 107–123

```
106 Захват лямбды — [this]
108 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
109 Вызывает ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } })
110 Вызывает ReplicationManager.TakeAuthorityOver({ { ObjectReplicator->TestObject } })
112 Объявляет — bool bReceivedResponse = false;
113 Объявляет — TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState({ .MuteChange = { .ObjectsToMute = { { ObjectReplicator->TestObject, {} } } } }) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; });
121 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
122 Возвращает Future
```

<a id="sym-148084"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c40d02::__anonaf4342c40e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 116 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c40d02::__anonaf4342c40e02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 116–120

```
115 Захват лямбды — [this, &bReceivedResponse]
117 Записывает в bReceivedResponse значение true
118 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
119 Возвращает Response
```

<a id="sym-148085"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c40f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 126 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c40f02
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — [this, RunTest]
127 Вызывает RunTest()
129 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
130 Вызывает TestEqual(TEXT("GetSyncControlledObjects().Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0)
```

<a id="sym-148086"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 133 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41002
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [this, RunTest]
134 Вызывает RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty()); })
```

<a id="sym-148087"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41002::__anonaf4342c41102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 135 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41002::__anonaf4342c41102(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [this]
136 Вызывает TestTrue(TEXT("No sync control in response"), Response.SyncControl.IsEmpty())
```

<a id="sym-148088"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 140 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41202
```

Лямбда AST · строки 140–152

```
139 Захват лямбды — [this, RunTest]
141 Вызывает RunTest()
142 Вызывает Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); })
```

<a id="sym-148089"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41202::__anonaf4342c41302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 145 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41202::__anonaf4342c41302(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 145–151

```
144 Захват лямбды — [this]
146 Вызывает TestTrue(TEXT("Object is muted"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject))
147 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1)
148 Вызывает TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0)
149 Вызывает TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0)
150 Вызывает TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0)
```

<a id="sym-148090"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 154 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c40c02::__anonaf4342c41402
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — [this, RunTest]
155 Вызывает RunTest()
157 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
158 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId })
159 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148091"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 164 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502
```

Лямбда AST · строки 164–229

```
163 Захват лямбды — [this]
165 Объявляет — const auto RunTest = [this]() { // In order to mute an object, it must be known to the server. So we must create a dummy stream before the put request. IConcertClientReplicationManager& ReceiverManager = Receiver->GetClientReplicationManager(); ReceiverManager.ChangeStream({ .StreamsToAdd = { { ObjectReplicator->CreateStream(StreamId) }} }); ReceiverManager.MuteObjects({ ObjectReplicator->TestObject }); IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Sender->GetEndpointId(), { .Streams = { ObjectReplicator->CreateStream(StreamId) } }); Request.NewStreams.Add(Receiver->GetEndpointId(), {}); Request.NewAuthorityState.Add(Sender->GetEndpointId(), { .Objects = {{ StreamId, ObjectReplicator->TestObject }} }); Request.MuteChange.ObjectsToUnmute.Add(ObjectReplicator->TestObject); bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = SenderManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; };
191 Вызывает It("The response contains sync control", [this, RunTest] { RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* SyncControlState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), SyncControlState && *SyncControlState); }); })
200 Вызывает It("The client thinks it has sync control", [this, RunTest] { RunTest(); IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager(); TestEqual(TEXT("GetSyncControlledObjects().Num()"), SenderManager.GetSyncControlledObjects().Num(), 1); TestTrue(TEXT("GetSyncControlledObjects().Contains(TestObject)"), SenderManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject })); })
208 Вызывает It("The object is not globally muted", [this, RunTest] { RunTest(); Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); }); })
221 Вызывает It("The object can be replicated", [this, RunTest] { RunTest(); Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereReplicated(*this); })
```

<a id="sym-148092"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 166 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41602()
```

Лямбда AST · строки 166–189

```
165 Захват лямбды — [this]
168 Объявляет — IConcertClientReplicationManager& ReceiverManager = Receiver->GetClientReplicationManager();
169 Вызывает ReceiverManager.ChangeStream({ .StreamsToAdd = { { ObjectReplicator->CreateStream(StreamId) }} })
170 Вызывает ReceiverManager.MuteObjects({ ObjectReplicator->TestObject })
172 Объявляет — IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager();
173 Объявляет — FConcertReplication_PutState_Request Request;
174 Вызывает Request.NewStreams.Add(Sender->GetEndpointId(), { .Streams = { ObjectReplicator->CreateStream(StreamId) } })
175 Вызывает Request.NewStreams.Add(Receiver->GetEndpointId(), {})
176 Вызывает Request.NewAuthorityState.Add(Sender->GetEndpointId(), { .Objects = {{ StreamId, ObjectReplicator->TestObject }} })
177 Вызывает Request.MuteChange.ObjectsToUnmute.Add(ObjectReplicator->TestObject)
178 Объявляет — bool bReceivedResponse = false;
179 Объявляет — TFuture<FConcertReplication_PutState_Response> Future = SenderManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); return Response; });
187 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
188 Возвращает Future
```

<a id="sym-148093"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41602::__anonaf4342c41702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 182 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41602::__anonaf4342c41702(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 182–186

```
181 Захват лямбды — [this, &bReceivedResponse]
183 Записывает в bReceivedResponse значение true
184 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
185 Возвращает Response
```

<a id="sym-148094"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 192 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41802
```

Лямбда AST · строки 192–199

```
191 Захват лямбды — [this, RunTest]
193 Вызывает RunTest().Next([this](FConcertReplication_PutState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* SyncControlState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), SyncControlState && *SyncControlState); })
```

<a id="sym-148095"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41802::__anonaf4342c41902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 194 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41802::__anonaf4342c41902(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 194–198

```
193 Захват лямбды — [this]
195 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1)
196 Объявляет — const bool* SyncControlState = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject });
197 Вызывает TestTrue(TEXT("Has Sync Control"), SyncControlState && *SyncControlState)
```

<a id="sym-148096"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 201 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41a02
```

Лямбда AST · строки 201–207

```
200 Захват лямбды — [this, RunTest]
202 Вызывает RunTest()
204 Объявляет — IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager();
205 Вызывает TestEqual(TEXT("GetSyncControlledObjects().Num()"), SenderManager.GetSyncControlledObjects().Num(), 1)
206 Вызывает TestTrue(TEXT("GetSyncControlledObjects().Contains(TestObject)"), SenderManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject }))
```

<a id="sym-148097"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 209 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41b02
```

Лямбда AST · строки 209–220

```
208 Захват лямбды — [this, RunTest]
210 Вызывает RunTest()
211 Вызывает Sender->GetClientReplicationManager() .QueryMuteState() .Next([this](FConcertReplication_QueryMuteState_Response&& Response) { TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0); TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0); })
```

<a id="sym-148098"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41b02::__anonaf4342c41c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 214 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41b02::__anonaf4342c41c02(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 214–219

```
213 Захват лямбды — [this]
215 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0)
216 Вызывает TestEqual(TEXT("ExplicitlyUnmutedObjects.Num()"), Response.ExplicitlyUnmutedObjects.Num(), 0)
217 Вызывает TestEqual(TEXT("ImplicitlyMutedObjects.Num()"), Response.ImplicitlyMutedObjects.Num(), 0)
218 Вызывает TestEqual(TEXT("ImplicitlyUnmutedObjects.Num()"), Response.ImplicitlyUnmutedObjects.Num(), 0)
```

<a id="sym-148099"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 222 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41502::__anonaf4342c41d02
```

Лямбда AST · строки 222–228

```
221 Захват лямбды — [this, RunTest]
223 Вызывает RunTest()
225 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
226 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, { *Sender, *Server, *Receiver }, { StreamId })
227 Вызывает ObjectReplicator->TestValuesWereReplicated(*this)
```

<a id="sym-148100"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 232 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02
```

Лямбда AST · строки 232–284

```
231 Захват лямбды — [this]
233 Вызывает BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = {{ ObjectReplicator->CreateStream(StreamId) }} }); ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject }); ensureMsgf(ReplicationManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject }), TEXT("Test not set up correctly.")); })
241 Вызывает It("When client loses sync control due to a mute change.", [this] { int32 EventCount = 0; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this, &EventCount](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1); const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has No Sync Control"), NewSyncControl && !*NewSyncControl); }); IConcertClientReplicationManager& ReplicationManager = Receiver->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); ReplicationManager.PutClientState(Request); TestEqual(TEXT("EventCount"), EventCount, 1); })
262 Вызывает It("When client gains sync control due to a mute change.", [this] { int32 EventCount = 0; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this, &EventCount](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1); const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has No Sync Control"), NewSyncControl && *NewSyncControl); }); IConcertClientReplicationManager& ReplicationManager = Receiver->GetClientReplicationManager(); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); FConcertReplication_PutState_Request Request; Request.MuteChange.ObjectsToUnmute.Add(ObjectReplicator->TestObject); ReplicationManager.PutClientState(Request); TestEqual(TEXT("EventCount"), EventCount, 1); })
```

<a id="sym-148101"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c41f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 234 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c41f02
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — [this]
235 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
236 Вызывает ReplicationManager.ChangeStream({ .StreamsToAdd = {{ ObjectReplicator->CreateStream(StreamId) }} })
237 Вызывает ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject })
238 Вызывает ensureMsgf(ReplicationManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject }), TEXT("Test not set up correctly."))
```

<a id="sym-148102"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 242 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42002
```

Лямбда AST · строки 242–261

```
241 Захват лямбды — [this]
243 Объявляет — int32 EventCount = 0;
244 Вызывает Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this, &EventCount](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1); const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has No Sync Control"), NewSyncControl && !*NewSyncControl); })
255 Объявляет — IConcertClientReplicationManager& ReplicationManager = Receiver->GetClientReplicationManager();
256 Объявляет — FConcertReplication_PutState_Request Request;
257 Вызывает Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject)
258 Вызывает ReplicationManager.PutClientState(Request)
260 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
```

<a id="sym-148103"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42002::__anonaf4342c42102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 246 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42002::__anonaf4342c42102(const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event)
```

Лямбда AST · строки 246–253

```
245 Захват лямбды — [this, &EventCount]
247 Операция — ++EventCount
249 Вызывает TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest)
250 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1)
251 Объявляет — const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject });
252 Вызывает TestTrue(TEXT("Has No Sync Control"), NewSyncControl && !*NewSyncControl)
```

<a id="sym-148104"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 263 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42202
```

Лямбда AST · строки 263–283

```
262 Захват лямбды — [this]
264 Объявляет — int32 EventCount = 0;
265 Вызывает Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this, &EventCount](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1); const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has No Sync Control"), NewSyncControl && *NewSyncControl); })
276 Объявляет — IConcertClientReplicationManager& ReplicationManager = Receiver->GetClientReplicationManager();
277 Вызывает ReplicationManager.MuteObjects({ ObjectReplicator->TestObject })
278 Объявляет — FConcertReplication_PutState_Request Request;
279 Вызывает Request.MuteChange.ObjectsToUnmute.Add(ObjectReplicator->TestObject)
280 Вызывает ReplicationManager.PutClientState(Request)
282 Вызывает TestEqual(TEXT("EventCount"), EventCount, 1)
```

<a id="sym-148105"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42202::__anonaf4342c42302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 267 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c41e02::__anonaf4342c42202::__anonaf4342c42302(const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event)
```

Лямбда AST · строки 267–274

```
266 Захват лямбды — [this, &EventCount]
268 Операция — ++EventCount
270 Вызывает TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest)
271 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Event.ChangeData.SyncControlChange.NewControlStates.Num(), 1)
272 Объявляет — const bool* NewSyncControl = Event.ChangeData.SyncControlChange.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject });
273 Вызывает TestTrue(TEXT("Has No Sync Control"), NewSyncControl && *NewSyncControl)
```

<a id="sym-148106"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c42402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 287 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c42402
```

Лямбда AST · строки 287–304

```
286 Захват лямбды — [this]
288 Вызывает Receiver->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event) { AddError(TEXT("Event was not expected")); })
294 Объявляет — FObjectTestReplicator BarReplicator;
295 Объявляет — IConcertClientReplicationManager& ReceiverManager = Receiver->GetClientReplicationManager();
296 Вызывает ReceiverManager.ChangeStream({ .StreamsToAdd = { BarReplicator.CreateStream(StreamId) } })
297 Вызывает ReceiverManager.TakeAuthorityOver({ BarReplicator.TestObject })
299 Объявляет — IConcertClientReplicationManager& SenderManager = Sender->GetClientReplicationManager();
300 Объявляет — FConcertReplication_PutState_Request Request;
301 Вызывает Request.NewStreams.Add(Sender->GetEndpointId(), {{ ObjectReplicator->CreateStream(StreamId) }})
302 Вызывает Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject)
303 Вызывает SenderManager.PutClientState(Request)
```

<a id="sym-148107"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c42402::__anonaf4342c42502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndMute.spec.cpp, строка 290 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndMuteSpec::Define::__anonaf4342c42402::__anonaf4342c42502(const FConcertSessionContext&, const FConcertReplication_ChangeClientEvent& Event)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this]
291 Вызывает AddError(TEXT("Event was not expected"))
```

<a id="sym-148108"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::MakeReplicationContext

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 23 · function

```
FObjectReplicationContext UE::ConcertSyncTests::Replication::ChangeClients::MakeReplicationContext(FReplicationClient & Sender) const
```

AST · строки 23–23

```
23 Возвращает { Sender, *Server, *Receiver }
```

<a id="sym-148109"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::BuildRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 25 · function

```
FConcertReplication_PutState_Request UE::ConcertSyncTests::Replication::ChangeClients::BuildRequest()
```

AST · строки 25–39

```
27 Объявляет — FConcertReplication_PutState_Request Request;
29 Объявляет — FConcertReplicationStreamArray OldSenderStreamContent { };
30 Вызывает Request.NewStreams.Add(OldSender->GetEndpointId(), OldSenderStreamContent)
32 Объявляет — FConcertReplicationStreamArray NewSenderStreamContent { { StreamData } };
33 Вызывает Request.NewStreams.Add(NewSender->GetEndpointId(), NewSenderStreamContent)
35 Объявляет — const FConcertObjectInStreamID ObjectId = { StreamId, ObjectReplicator->TestObject };
36 Вызывает Request.NewAuthorityState.Add(NewSender->GetEndpointId(), { { ObjectId } })
38 Возвращает Request
```

<a id="sym-148110"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 41 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases()
```

AST · строки 41–90

```
43 Вызывает It("OldSender has empty state", [this] { const IConcertClientReplicationManager& ReplicationManager = OldSender->GetClientReplicationManager(); TestEqual(TEXT("RegisteredStreams.Num()"), ReplicationManager.GetRegisteredStreams().Num(), 0); TestEqual(TEXT("ClientOwnedObjects.Num()"), ReplicationManager.GetClientOwnedObjects().Num(), 0); TestEqual(TEXT("SyncControl.Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0); })
51 Вызывает It("NewSender has correct state", [this] { const IConcertClientReplicationManager& ReplicationManager = NewSender->GetClientReplicationManager(); const TArray<FConcertReplicationStream> Streams = ReplicationManager.GetRegisteredStreams(); if (Streams.Num() != 1) { AddError(TEXT("Expected 1 stream")); return; } TestEqual(TEXT("Stream content"), Streams[0], StreamData); const TMap<FSoftObjectPath, TSet<FGuid>> AuthorityObjects = ReplicationManager.GetClientOwnedObjects(); const TSet<FGuid>* AuthorityStreams = AuthorityObjects.Find(ObjectReplicator->TestObject); if (!AuthorityStreams) { AddError(TEXT("Expected authority")); return; } TestEqual(TEXT("AuthorityStreams.Num()"), AuthorityStreams->Num(), 1); TestTrue(TEXT("AuthorityStreams.Contains(StreamId)"), AuthorityStreams->Contains(StreamId)); TestEqual(TEXT("AuthorityObjects.Num()"), AuthorityObjects.Num(), 1); const TSet<FConcertObjectInStreamID> SyncControl = ReplicationManager.GetSyncControlledObjects(); TestEqual(TEXT("SyncControl.Num()"), SyncControl.Num(), 1); TestTrue(TEXT("SyncControl.Contains(TestObject)"), SyncControl.Contains({ StreamId, ObjectReplicator->TestObject })); })
79 Вызывает It("OldSender cannot replicate", [this] { ObjectReplicator->SimulateSendObjectToReceiver(*this, { *OldSender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); })
85 Вызывает It("NewSender can replicate", [this] { ObjectReplicator->SimulateSendObjectToReceiver(*this, { *NewSender, *Server, *Receiver }, { StreamId }); ObjectReplicator->TestValuesWereReplicated(*this); })
```

<a id="sym-148111"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 44 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820102
```

Лямбда AST · строки 44–49

```
43 Захват лямбды — [this]
45 Объявляет — const IConcertClientReplicationManager& ReplicationManager = OldSender->GetClientReplicationManager();
46 Вызывает TestEqual(TEXT("RegisteredStreams.Num()"), ReplicationManager.GetRegisteredStreams().Num(), 0)
47 Вызывает TestEqual(TEXT("ClientOwnedObjects.Num()"), ReplicationManager.GetClientOwnedObjects().Num(), 0)
48 Вызывает TestEqual(TEXT("SyncControl.Num()"), ReplicationManager.GetSyncControlledObjects().Num(), 0)
```

<a id="sym-148112"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 52 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820202
```

Лямбда AST · строки 52–77

```
51 Захват лямбды — [this]
53 Объявляет — const IConcertClientReplicationManager& ReplicationManager = NewSender->GetClientReplicationManager();
55 Объявляет — const TArray<FConcertReplicationStream> Streams = ReplicationManager.GetRegisteredStreams();
56 Если (Streams.Num() != 1)
58   Вызывает AddError(TEXT("Expected 1 stream"))
59   Завершает вызов без значения
61 Вызывает TestEqual(TEXT("Stream content"), Streams[0], StreamData)
63 Объявляет — const TMap<FSoftObjectPath, TSet<FGuid>> AuthorityObjects = ReplicationManager.GetClientOwnedObjects();
64 Объявляет — const TSet<FGuid>* AuthorityStreams = AuthorityObjects.Find(ObjectReplicator->TestObject);
65 Если (!AuthorityStreams)
67   Вызывает AddError(TEXT("Expected authority"))
68   Завершает вызов без значения
70 Вызывает TestEqual(TEXT("AuthorityStreams.Num()"), AuthorityStreams->Num(), 1)
71 Вызывает TestTrue(TEXT("AuthorityStreams.Contains(StreamId)"), AuthorityStreams->Contains(StreamId))
72 Вызывает TestEqual(TEXT("AuthorityObjects.Num()"), AuthorityObjects.Num(), 1)
74 Объявляет — const TSet<FConcertObjectInStreamID> SyncControl = ReplicationManager.GetSyncControlledObjects();
75 Вызывает TestEqual(TEXT("SyncControl.Num()"), SyncControl.Num(), 1)
76 Вызывает TestTrue(TEXT("SyncControl.Contains(TestObject)"), SyncControl.Contains({ StreamId, ObjectReplicator->TestObject }))
```

<a id="sym-148113"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 80 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820302
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [this]
81 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, { *OldSender, *Server, *Receiver }, { StreamId })
82 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148114"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 86 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::BuildReplicationCases::__anon8b6c7f820402
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [this]
87 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, { *NewSender, *Server, *Receiver }, { StreamId })
88 Вызывает ObjectReplicator->TestValuesWereReplicated(*this)
```

<a id="sym-148115"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 91 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FPutStateAndReplicateSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148116"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 97 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define()
```

AST · строки 97–157

```
99 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); OldSender = &Server->ConnectClient(); NewSender = &Server->ConnectClient(); Receiver = &Server->ConnectClient(); StreamData = ObjectReplicator->CreateStream(StreamId); OldSender->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId)); NewSender->JoinReplication(); Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); OldSender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }); OldSender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); NewSender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); // Just double-checking that we set up the test correctly... ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeReplicationContext(*OldSender), { StreamId }); ObjectReplicator->TestValuesWereReplicated(*this); })
120 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
126 Вызывает Describe("When Receiver transfers from OldSender to NewSender", [this] { BeforeEach([this] { Receiver->GetClientReplicationManager().PutClientState(BuildRequest()); }); BuildReplicationCases(); })
136 Вызывает Describe("When NewSender transfers from OldSender to NewSender", [this] { BeforeEach([this] { bool bReceivedResponse = false; NewSender->GetClientReplicationManager() .PutClientState(BuildRequest()) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("IsSuccess"), Response.IsSuccess()); const bool* pbHasSyncControl = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), pbHasSyncControl && *pbHasSyncControl); TestEqual(TEXT("SyncControl.Num()"), Response.SyncControl.NewControlStates.Num(), 1); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); }); BuildReplicationCases(); })
```

<a id="sym-148117"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 100 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820502
```

Лямбда AST · строки 100–119

```
99 Захват лямбды — [this]
101 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
102 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
103 Записывает в OldSender значение &Server->ConnectClient()
104 Записывает в NewSender значение &Server->ConnectClient()
105 Записывает в Receiver значение &Server->ConnectClient()
107 Записывает в StreamData значение ObjectReplicator->CreateStream(StreamId)
108 Вызывает OldSender->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId))
109 Вызывает NewSender->JoinReplication()
110 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
112 Вызывает OldSender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject })
113 Вызывает OldSender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
114 Вызывает NewSender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
117 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeReplicationContext(*OldSender), { StreamId })
118 Вызывает ObjectReplicator->TestValuesWereReplicated(*this)
```

<a id="sym-148118"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 121 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820602
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [this]
122 Вызывает Server.Reset()
123 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148119"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 127 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820702
```

Лямбда AST · строки 127–134

```
126 Захват лямбды — [this]
128 Вызывает BeforeEach([this] { Receiver->GetClientReplicationManager().PutClientState(BuildRequest()); })
133 Вызывает BuildReplicationCases()
```

<a id="sym-148120"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820702::__anon8b6c7f820802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 129 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820702::__anon8b6c7f820802
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this]
130 Вызывает Receiver->GetClientReplicationManager().PutClientState(BuildRequest())
```

<a id="sym-148121"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 137 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820902
```

Лямбда AST · строки 137–156

```
136 Захват лямбды — [this]
138 Вызывает BeforeEach([this] { bool bReceivedResponse = false; NewSender->GetClientReplicationManager() .PutClientState(BuildRequest()) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("IsSuccess"), Response.IsSuccess()); const bool* pbHasSyncControl = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), pbHasSyncControl && *pbHasSyncControl); TestEqual(TEXT("SyncControl.Num()"), Response.SyncControl.NewControlStates.Num(), 1); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); })
155 Вызывает BuildReplicationCases()
```

<a id="sym-148122"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820902::__anon8b6c7f820a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 139 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820902::__anon8b6c7f820a02
```

Лямбда AST · строки 139–153

```
138 Захват лямбды — [this]
140 Объявляет — bool bReceivedResponse = false;
141 Вызывает NewSender->GetClientReplicationManager() .PutClientState(BuildRequest()) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("IsSuccess"), Response.IsSuccess()); const bool* pbHasSyncControl = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Has Sync Control"), pbHasSyncControl && *pbHasSyncControl); TestEqual(TEXT("SyncControl.Num()"), Response.SyncControl.NewControlStates.Num(), 1); })
152 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
```

<a id="sym-148123"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820902::__anon8b6c7f820a02::__anon8b6c7f820b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateAndReplicate.spec.cpp, строка 144 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateAndReplicateSpec::Define::__anon8b6c7f820902::__anon8b6c7f820a02::__anon8b6c7f820b02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — [this, &bReceivedResponse]
145 Записывает в bReceivedResponse значение true
146 Вызывает TestTrue(TEXT("IsSuccess"), Response.IsSuccess())
148 Объявляет — const bool* pbHasSyncControl = Response.SyncControl.NewControlStates.Find({ StreamId, ObjectReplicator->TestObject });
149 Вызывает TestTrue(TEXT("Has Sync Control"), pbHasSyncControl && *pbHasSyncControl)
150 Вызывает TestEqual(TEXT("SyncControl.Num()"), Response.SyncControl.NewControlStates.Num(), 1)
```

<a id="sym-148124"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::TestRequestHasErrorCode

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 15 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::TestRequestHasErrorCode(EConcertReplicationPutStateResponseCode ExpectedErrorCode,EConcertSyncSessionFlags Flags,FConcertReplication_PutState_Request Request={})
```

AST · строки 15–31

```
17 Объявляет — TUniquePtr<FReplicationServer> Server = MakeUnique<FReplicationServer>(*this, Flags);
18 Объявляет — FReplicationClient& Client = Server->ConnectClient();
19 Вызывает check(Client.GetEndpointId() == ClientId)
20 Вызывает Client.JoinReplication()
22 Объявляет — bool bReceivedResponse = false;
23 Вызывает Client.GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse, ExpectedErrorCode](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Error code"), Response.ResponseCode, ExpectedErrorCode); })
30 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148125"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::TestRequestHasErrorCode::__anon6a3d32ce0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 26 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::TestRequestHasErrorCode::__anon6a3d32ce0102(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 26–29

```
25 Захват лямбды — [this, &bReceivedResponse, ExpectedErrorCode]
27 Записывает в bReceivedResponse значение true
28 Вызывает TestEqual(TEXT("Error code"), Response.ResponseCode, ExpectedErrorCode)
```

<a id="sym-148126"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 32 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FPutStateDisabledSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148127"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 38 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define()
```

AST · строки 38–71

```
40 Вызывает It("When EConcertSyncSessionFlags::ShouldEnableRemoteEditing is not set, then FConcertReplication_PutState_Request fails.", [this] { TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::FeatureDisabled, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldEnableRemoteEditing ); })
48 Вызывает Describe("When EConcertSyncSessionFlags::ShouldEnableRemoteEditing is set but EConcertSyncSessionFlags::ShouldAllowGlobalMuting is not", [this] { It("When mute request is empty, the request succeeds", [this] { TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::Success, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldAllowGlobalMuting ); }); It("When mute request is non-empty, the request fails", [this] { FObjectTestReplicator ObjectReplicator; FConcertReplication_PutState_Request Request; Request.NewStreams.Add(ClientId, {{ ObjectReplicator.CreateStream() }}); Request.MuteChange.ObjectsToMute.Add({ ObjectReplicator.TestObject }); TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::FeatureDisabled, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldAllowGlobalMuting, Request ); }); })
```

<a id="sym-148128"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 41 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0202
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [this]
42 Вызывает TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::FeatureDisabled, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldEnableRemoteEditing )
```

<a id="sym-148129"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 49 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0302
```

Лямбда AST · строки 49–70

```
48 Захват лямбды — [this]
50 Вызывает It("When mute request is empty, the request succeeds", [this] { TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::Success, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldAllowGlobalMuting ); })
57 Вызывает It("When mute request is non-empty, the request fails", [this] { FObjectTestReplicator ObjectReplicator; FConcertReplication_PutState_Request Request; Request.NewStreams.Add(ClientId, {{ ObjectReplicator.CreateStream() }}); Request.MuteChange.ObjectsToMute.Add({ ObjectReplicator.TestObject }); TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::FeatureDisabled, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldAllowGlobalMuting, Request ); })
```

<a id="sym-148130"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0302::__anon6a3d32ce0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 51 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0302::__anon6a3d32ce0402
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — [this]
52 Вызывает TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::Success, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldAllowGlobalMuting )
```

<a id="sym-148131"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0302::__anon6a3d32ce0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateDisabled.spec.cpp, строка 58 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateDisabledSpec::Define::__anon6a3d32ce0302::__anon6a3d32ce0502
```

Лямбда AST · строки 58–69

```
57 Захват лямбды — [this]
59 Объявляет — FObjectTestReplicator ObjectReplicator;
60 Объявляет — FConcertReplication_PutState_Request Request;
61 Вызывает Request.NewStreams.Add(ClientId, {{ ObjectReplicator.CreateStream() }})
62 Вызывает Request.MuteChange.ObjectsToMute.Add({ ObjectReplicator.TestObject })
64 Вызывает TestRequestHasErrorCode( EConcertReplicationPutStateResponseCode::FeatureDisabled, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldAllowGlobalMuting, Request )
```

<a id="sym-148132"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 22 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FPutStateMiscSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148133"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 25 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define()
```

AST · строки 25–124

```
27 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); Client1 = &Server->ConnectClient(); Client2 = &Server->ConnectClient(); Client1->JoinReplication(); Client2->JoinReplication(); })
37 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
44 Вызывает Describe("When a put request removes client state", [this] { BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }); ReplicationManager.PutClientState({ .NewStreams = { { Client1->GetEndpointId(), {} } } }); }); It("The client state can create a new stream", [this] { bool bReceivedResponse = false; Client1->GetClientReplicationManager() .ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }) .Next([this, &bReceivedResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); }); It("The stream has been fully deleted from the session", [this] { bool bReceivedResponse = false; Client1->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client1->GetEndpointId() } }) .Next([this, &bReceivedResponse](FConcertReplication_QueryReplicationInfo_Response&& Response) { bReceivedResponse = true; const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client1->GetEndpointId()); TestTrue(TEXT("No streams"), ClientInfo && ClientInfo->Streams.IsEmpty()); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); }); })
82 Вызывает It("OnPreRemoteEditApplied and OnPostRemoteEditApplied are triggered in right order", [this] { const FClientEventRecorder EventRecorder(Client1->GetClientReplicationManager()); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), {{ ObjectReplicator->CreateStream(StreamId) }}); Request.NewAuthorityState.Add(Client1->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject }); Client2->GetClientReplicationManager().PutClientState(Request); const TArray<EEventType>& ActualOrder = EventRecorder.GetEventOrder(); if (ActualOrder.Num() < 8) // There is Pre & Post for the 4 events: Stream, Authority, SyncControl, RemoteEdit { AddError(TEXT("No all events included")); return; } TestEqual(TEXT("PreRemoteEditApplied comes first"), ActualOrder[0], EEventType::PreRemoteEditApplied); TestEqual(TEXT("PreRemoteEditApplied comes last"), ActualOrder[ActualOrder.Num() - 1], EEventType::PostRemoteEditApplied); const int32 NumPreRemoteEditAppliedBroadcasts = Algo::Count(ActualOrder, EEventType::PreRemoteEditApplied); const int32 NumPostRemoteEditAppliedBroadcasts = Algo::Count(ActualOrder, EEventType::PostRemoteEditApplied); TestEqual(TEXT("PreRemoteEditApplied appears once"), NumPreRemoteEditAppliedBroadcasts, 1); TestEqual(TEXT("PostRemoteEditApplied appears once"), NumPostRemoteEditAppliedBroadcasts, 1); })
105 Вызывает It("OnPreRemoteEditApplied and OnPostRemoteEditApplied have right reason", [this] { int32 EventCount = 0; IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); const auto HandleEvent = [this, &EventCount](const ConcertSyncClient::Replication::FRemoteEditEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); }; ReplicationManager.OnPreRemoteEditApplied().AddLambda(HandleEvent); ReplicationManager.OnPostRemoteEditApplied().AddLambda(HandleEvent); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), {{ ObjectReplicator->CreateStream(StreamId) }}); Request.NewAuthorityState.Add(Client1->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject }); Client2->GetClientReplicationManager().PutClientState(Request); TestEqual(TEXT("EventCount"), EventCount, 2); })
```

<a id="sym-148134"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 28 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420102
```

Лямбда AST · строки 28–36

```
27 Захват лямбды — [this]
29 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
30 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
31 Записывает в Client1 значение &Server->ConnectClient()
32 Записывает в Client2 значение &Server->ConnectClient()
34 Вызывает Client1->JoinReplication()
35 Вызывает Client2->JoinReplication()
```

<a id="sym-148135"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 38 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420202
```

Лямбда AST · строки 38–41

```
37 Захват лямбды — [this]
39 Вызывает Server.Reset()
40 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148136"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 45 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302
```

Лямбда AST · строки 45–80

```
44 Захват лямбды — [this]
46 Вызывает BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }); ReplicationManager.PutClientState({ .NewStreams = { { Client1->GetEndpointId(), {} } } }); })
53 Вызывает It("The client state can create a new stream", [this] { bool bReceivedResponse = false; Client1->GetClientReplicationManager() .ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }) .Next([this, &bReceivedResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); })
66 Вызывает It("The stream has been fully deleted from the session", [this] { bool bReceivedResponse = false; Client1->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client1->GetEndpointId() } }) .Next([this, &bReceivedResponse](FConcertReplication_QueryReplicationInfo_Response&& Response) { bReceivedResponse = true; const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client1->GetEndpointId()); TestTrue(TEXT("No streams"), ClientInfo && ClientInfo->Streams.IsEmpty()); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); })
```

<a id="sym-148137"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 47 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420402
```

Лямбда AST · строки 47–51

```
46 Захват лямбды — [this]
48 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager();
49 Вызывает ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } })
50 Вызывает ReplicationManager.PutClientState({ .NewStreams = { { Client1->GetEndpointId(), {} } } })
```

<a id="sym-148138"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 54 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420502
```

Лямбда AST · строки 54–64

```
53 Захват лямбды — [this]
55 Объявляет — bool bReceivedResponse = false;
56 Вызывает Client1->GetClientReplicationManager() .ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }) .Next([this, &bReceivedResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); })
63 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
```

<a id="sym-148139"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420502::__anonfd4540420602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 59 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420502::__anonfd4540420602(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [this, &bReceivedResponse]
60 Записывает в bReceivedResponse значение true
61 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
```

<a id="sym-148140"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 67 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420702
```

Лямбда AST · строки 67–79

```
66 Захват лямбды — [this]
68 Объявляет — bool bReceivedResponse = false;
69 Вызывает Client1->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client1->GetEndpointId() } }) .Next([this, &bReceivedResponse](FConcertReplication_QueryReplicationInfo_Response&& Response) { bReceivedResponse = true; const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client1->GetEndpointId()); TestTrue(TEXT("No streams"), ClientInfo && ClientInfo->Streams.IsEmpty()); })
78 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
```

<a id="sym-148141"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420702::__anonfd4540420802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 72 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420302::__anonfd4540420702::__anonfd4540420802(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 72–77

```
71 Захват лямбды — [this, &bReceivedResponse]
73 Записывает в bReceivedResponse значение true
75 Объявляет — const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client1->GetEndpointId());
76 Вызывает TestTrue(TEXT("No streams"), ClientInfo && ClientInfo->Streams.IsEmpty())
```

<a id="sym-148142"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 83 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420902
```

Лямбда AST · строки 83–104

```
82 Захват лямбды — [this]
84 Объявляет — const FClientEventRecorder EventRecorder(Client1->GetClientReplicationManager());
85 Объявляет — FConcertReplication_PutState_Request Request;
86 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), {{ ObjectReplicator->CreateStream(StreamId) }})
87 Вызывает Request.NewAuthorityState.Add(Client1->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject })
88 Вызывает Client2->GetClientReplicationManager().PutClientState(Request)
90 Объявляет — const TArray<EEventType>& ActualOrder = EventRecorder.GetEventOrder();
91 Если (ActualOrder.Num() < 8)
93   Вызывает AddError(TEXT("No all events included"))
94   Завершает вызов без значения
97 Вызывает TestEqual(TEXT("PreRemoteEditApplied comes first"), ActualOrder[0], EEventType::PreRemoteEditApplied)
98 Вызывает TestEqual(TEXT("PreRemoteEditApplied comes last"), ActualOrder[ActualOrder.Num() - 1], EEventType::PostRemoteEditApplied)
100 Объявляет — const int32 NumPreRemoteEditAppliedBroadcasts = Algo::Count(ActualOrder, EEventType::PreRemoteEditApplied);
101 Объявляет — const int32 NumPostRemoteEditAppliedBroadcasts = Algo::Count(ActualOrder, EEventType::PostRemoteEditApplied);
102 Вызывает TestEqual(TEXT("PreRemoteEditApplied appears once"), NumPreRemoteEditAppliedBroadcasts, 1)
103 Вызывает TestEqual(TEXT("PostRemoteEditApplied appears once"), NumPostRemoteEditAppliedBroadcasts, 1)
```

<a id="sym-148143"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 106 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420a02
```

Лямбда AST · строки 106–123

```
105 Захват лямбды — [this]
107 Объявляет — int32 EventCount = 0;
108 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager();
109 Объявляет — const auto HandleEvent = [this, &EventCount](const ConcertSyncClient::Replication::FRemoteEditEvent& Event) { ++EventCount; TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest); };
114 Вызывает ReplicationManager.OnPreRemoteEditApplied().AddLambda(HandleEvent)
115 Вызывает ReplicationManager.OnPostRemoteEditApplied().AddLambda(HandleEvent)
117 Объявляет — FConcertReplication_PutState_Request Request;
118 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), {{ ObjectReplicator->CreateStream(StreamId) }})
119 Вызывает Request.NewAuthorityState.Add(Client1->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject })
120 Вызывает Client2->GetClientReplicationManager().PutClientState(Request)
122 Вызывает TestEqual(TEXT("EventCount"), EventCount, 2)
```

<a id="sym-148144"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420a02::__anonfd4540420b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateMisc.spec.cpp, строка 110 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateMiscSpec::Define::__anonfd4540420a02::__anonfd4540420b02(const ConcertSyncClient::Replication::FRemoteEditEvent& Event)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this, &EventCount]
111 Операция — ++EventCount
112 Вызывает TestEqual(TEXT("Reason"), Event.Reason, EConcertReplicationChangeClientReason::PutRequest)
```

<a id="sym-148145"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::GetReplicatedObjectInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 24 · function

```
const FConcertReplicatedObjectInfo & UE::ConcertSyncTests::Replication::ChangeClients::GetReplicatedObjectInfo() const
```

Возвращает результат индексирования StreamData.BaseDescription.ReplicationMap.ReplicatedObjects значением ObjectReplicator->TestObject. Проверка допустимости индекса внутри оператора [] зависит от типа StreamData.BaseDescription.ReplicationMap.ReplicatedObjects.

Границы Ctags · строки 24–24

```
24 Возвращает StreamData.BaseDescription.ReplicationMap.ReplicatedObjects[ObjectReplicator->TestObject]
```

<a id="sym-148146"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::GetReplicatedProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 25 · function

```
const TSet<FConcertPropertyChain> & UE::ConcertSyncTests::Replication::ChangeClients::GetReplicatedProperties() const
```

Границы Ctags · строки 25–25

```
25 Возвращает GetReplicatedObjectInfo().PropertySelection.ReplicatedProperties
```

<a id="sym-148147"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::TestClientHasConflictWith

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 27 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::TestClientHasConflictWith(const FConcertReplication_PutState_Response & Response,const FGuid & ClientThatHasConflict,const FGuid & ClientConflictingWith)
```

AST · строки 27–46

```
29 Объявляет — const FConcertAuthorityConflictArray* AuthorityErrors = Response.AuthorityChangeConflicts.Find(ClientThatHasConflict);
30 Если (!AuthorityErrors)
32   Вызывает AddError(TEXT("No error generated"))
33   Завершает вызов без значения
36 Если (AuthorityErrors->Conflicts.Num() != 1)
38   Вызывает AddError(TEXT("Expected exactly 1 error"))
39   Завершает вызов без значения
42 Объявляет — const FConcertAuthorityConflict& Conflict = AuthorityErrors->Conflicts[0];
43 Объявляет — const FConcertObjectInStreamID AttemptedObjectId { StreamId, ObjectReplicator->TestObject };
44 Вызывает TestEqual(TEXT("AttemptedObject"), Conflict.AttemptedObject, AttemptedObjectId)
45 Вызывает TestEqual(TEXT("ConflictingObject"), Conflict.ConflictingObject, { { AttemptedObjectId }, ClientConflictingWith })
```

<a id="sym-148148"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 47 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FPutStateRejectionSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148149"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 50 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define()
```

AST с фрагментами · строки 50–285

```
52 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); Client1 = &Server->ConnectClient(); Client2 = &Server->ConnectClient(); Client1->JoinReplication(); Client2->JoinReplication(); StreamData = ObjectReplicator->CreateStream(StreamId); StreamData_FloatOnly = ObjectReplicator->CreateStreamWithProperties(StreamId, EPropertyTypeFlags::Float); StreamData_VectorOnly = ObjectReplicator->CreateStreamWithProperties(StreamId, EPropertyTypeFlags::Vector); })
65 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
71 Вызывает Describe("When an endpoint ID is invalid", [this] { const auto MakeRequest = [this](EConcertReplicationPutStateFlags Flags) { const FGuid& ClientId = Client1->GetEndpointId(); FConcertReplication_PutState_Request Request; Request.Flags = Flags; Request.NewStreams.Add(Client1->GetEndpointId(), {{ StreamData }}); Request.NewStreams.Add(FGuid(~ClientId.A, 0, 0, 0), {{ StreamData }}); return Request; }; It("EConcertReplicationChangeClientsFlags::SkipDisconnectedClients is set, the request succeeds", [this, MakeRequest] { IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); bool bReceivedResponse = false; ReplicationManager .PutClientState(MakeRequest(EConcertReplicationPutStateFlags::SkipDisconnectedClients)) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); TestEqual(TEXT("Stream data was applied"), ReplicationManager.GetRegisteredStreams(), { StreamData }); }); It("EConcertReplicationChangeClientsFlags::SkipDisconnectedClients not set, the request fails.", [this, MakeRequest] { bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(MakeRequest(EConcertReplicationPutStateFlags::None)) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::ClientUnknown); TestEqual(TEXT("1 unknown endpoint"), Response.UnknownEndpoints.Num(), 1); const FGuid ExpectedEndpoint = FGuid(~Client1->GetEndpointId().A, 0, 0, 0); TestTrue(TEXT("UnknwonEndpoints contains the invalid endpoint"), Response.UnknownEndpoints.Contains(ExpectedEndpoint)); }); TestTrue(TEXT("Received response"), bReceivedResponse); }); })
116 Вызывает It("When creating stream with the same content for 2 clients, the request succeeds.", [this] { const FConcertReplication_ChangeStream_Request StreamChange { .StreamsToAdd = { StreamData } }; FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), {{ StreamData }}); Request.NewStreams.Add(Client2->GetEndpointId(), {{ StreamData }}); bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
134 Вызывает Describe("When client 1 has authority over object", [this] { BeforeEach([this] { const FConcertReplication_ChangeStream_Request StreamChange { .StreamsToAdd = { StreamData_FloatOnly } }; Client1->GetClientReplicationManager().ChangeStream(StreamChange); Client1->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }); Client2->GetClientReplicationManager().ChangeStream(StreamChange); }); It("When request tries to give client 2 authority, the request fails", [this] { FConcertReplication_PutState_Request Request; Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); bool bReceivedResponse = false; Client1->GetClientReplicationManager().PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::AuthorityConflict); TestEqual(TEXT("AuthorityErrors.Num()"), Response.AuthorityChangeConflicts.Num(), 1); TestClientHasConflictWith(Response, Client2->GetEndpointId(), Client1->GetEndpointId()); }); TestTrue(TEXT("Received response"), bReceivedResponse); }); It("When request removes authority from client 1 and gives it to client 2, the request succeeds", [this] { FConcertReplication_PutState_Request Request; Request.NewAuthorityState.Add(Client1->GetEndpointId(), {}); Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); }); It("When request changes client 1's stream so it no longer overlaps with client 2, and gives client 2 authority, the request succeeds", [this] { FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), { .Streams { StreamData_VectorOnly } }); Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); }); })
198 Вызывает It("When request tries to give two clients overlapping authority, the request fails", [this] { FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), { .Streams { StreamData } }); Request.NewStreams.Add(Client2->GetEndpointId(), { .Streams { StreamData } }); Request.NewAuthorityState.Add(Client1->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::AuthorityConflict); TestEqual(TEXT("AuthorityErrors.Num()"), Response.AuthorityChangeConflicts.Num(), 2); TestClientHasConflictWith(Response, Client1->GetEndpointId(), Client2->GetEndpointId()); TestClientHasConflictWith(Response, Client2->GetEndpointId(), Client1->GetEndpointId()); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
220 Вызывает It("When request tries to mute object that is unknown, the request fails", [this] { FConcertReplication_PutState_Request Request; Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::MuteError); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
235 Вызывает It("When request tries to mute object that will become unknown, the request fails", [this] { IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = { StreamData } }); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId()); Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); bool bReceivedResponse = false; ReplicationManager.PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::MuteError); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
252 Вызывает It("When request tries to mute an object that will become known, the request succeeds", [this] { IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), {{ StreamData }}); Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject); bool bReceivedResponse = false; ReplicationManager.PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
269 Вызывает It("When request puts an empty stream, the request fails", [this] { IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), { .Streams= { FConcertReplicationStream{} } }); bool bReceivedResponse = false; ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::StreamError); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); })
```

<a id="sym-148150"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 53 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590102
```

Лямбда AST · строки 53–64

```
52 Захват лямбды — [this]
54 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
55 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
56 Записывает в Client1 значение &Server->ConnectClient()
57 Записывает в Client2 значение &Server->ConnectClient()
58 Вызывает Client1->JoinReplication()
59 Вызывает Client2->JoinReplication()
61 Записывает в StreamData значение ObjectReplicator->CreateStream(StreamId)
62 Записывает в StreamData_FloatOnly значение ObjectReplicator->CreateStreamWithProperties(StreamId, EPropertyTypeFlags::Float)
63 Записывает в StreamData_VectorOnly значение ObjectReplicator->CreateStreamWithProperties(StreamId, EPropertyTypeFlags::Vector)
```

<a id="sym-148151"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 66 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590202
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [this]
67 Вызывает Server.Reset()
68 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148152"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 72 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302
```

Лямбда AST · строки 72–114

```
71 Захват лямбды — [this]
73 Объявляет — const auto MakeRequest = [this](EConcertReplicationPutStateFlags Flags) { const FGuid& ClientId = Client1->GetEndpointId(); FConcertReplication_PutState_Request Request; Request.Flags = Flags; Request.NewStreams.Add(Client1->GetEndpointId(), {{ StreamData }}); Request.NewStreams.Add(FGuid(~ClientId.A, 0, 0, 0), {{ StreamData }}); return Request; };
83 Вызывает It("EConcertReplicationChangeClientsFlags::SkipDisconnectedClients is set, the request succeeds", [this, MakeRequest] { IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager(); bool bReceivedResponse = false; ReplicationManager .PutClientState(MakeRequest(EConcertReplicationPutStateFlags::SkipDisconnectedClients)) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); TestEqual(TEXT("Stream data was applied"), ReplicationManager.GetRegisteredStreams(), { StreamData }); })
99 Вызывает It("EConcertReplicationChangeClientsFlags::SkipDisconnectedClients not set, the request fails.", [this, MakeRequest] { bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(MakeRequest(EConcertReplicationPutStateFlags::None)) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::ClientUnknown); TestEqual(TEXT("1 unknown endpoint"), Response.UnknownEndpoints.Num(), 1); const FGuid ExpectedEndpoint = FGuid(~Client1->GetEndpointId().A, 0, 0, 0); TestTrue(TEXT("UnknwonEndpoints contains the invalid endpoint"), Response.UnknownEndpoints.Contains(ExpectedEndpoint)); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
```

<a id="sym-148153"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 74 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590402(EConcertReplicationPutStateFlags Flags)
```

Лямбда AST · строки 74–81

```
73 Захват лямбды — [this]
75 Объявляет — const FGuid& ClientId = Client1->GetEndpointId();
76 Объявляет — FConcertReplication_PutState_Request Request;
77 Записывает в Request.Flags значение Flags
78 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), {{ StreamData }})
79 Вызывает Request.NewStreams.Add(FGuid(~ClientId.A, 0, 0, 0), {{ StreamData }})
80 Возвращает Request
```

<a id="sym-148154"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 84 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590502
```

Лямбда AST · строки 84–98

```
83 Захват лямбды — [this, MakeRequest]
85 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager();
87 Объявляет — bool bReceivedResponse = false;
88 Вызывает ReplicationManager .PutClientState(MakeRequest(EConcertReplicationPutStateFlags::SkipDisconnectedClients)) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); })
96 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
97 Вызывает TestEqual(TEXT("Stream data was applied"), ReplicationManager.GetRegisteredStreams(), { StreamData })
```

<a id="sym-148155"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590502::__anon78df14590602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 91 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590502::__anon78df14590602(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — [this, &bReceivedResponse]
92 Записывает в bReceivedResponse значение true
93 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
```

<a id="sym-148156"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 100 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590702
```

Лямбда AST · строки 100–113

```
99 Захват лямбды — [this, MakeRequest]
101 Объявляет — bool bReceivedResponse = false;
102 Вызывает Client1->GetClientReplicationManager() .PutClientState(MakeRequest(EConcertReplicationPutStateFlags::None)) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::ClientUnknown); TestEqual(TEXT("1 unknown endpoint"), Response.UnknownEndpoints.Num(), 1); const FGuid ExpectedEndpoint = FGuid(~Client1->GetEndpointId().A, 0, 0, 0); TestTrue(TEXT("UnknwonEndpoints contains the invalid endpoint"), Response.UnknownEndpoints.Contains(ExpectedEndpoint)); })
112 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148157"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590702::__anon78df14590802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 105 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590302::__anon78df14590702::__anon78df14590802(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 105–111

```
104 Захват лямбды — [this, &bReceivedResponse]
106 Записывает в bReceivedResponse значение true
107 Вызывает TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::ClientUnknown)
108 Вызывает TestEqual(TEXT("1 unknown endpoint"), Response.UnknownEndpoints.Num(), 1)
109 Объявляет — const FGuid ExpectedEndpoint = FGuid(~Client1->GetEndpointId().A, 0, 0, 0);
110 Вызывает TestTrue(TEXT("UnknwonEndpoints contains the invalid endpoint"), Response.UnknownEndpoints.Contains(ExpectedEndpoint))
```

<a id="sym-148158"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 117 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590902
```

Лямбда AST · строки 117–132

```
116 Захват лямбды — [this]
118 Объявляет — const FConcertReplication_ChangeStream_Request StreamChange { .StreamsToAdd = { StreamData } };
119 Объявляет — FConcertReplication_PutState_Request Request;
120 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), {{ StreamData }})
121 Вызывает Request.NewStreams.Add(Client2->GetEndpointId(), {{ StreamData }})
123 Объявляет — bool bReceivedResponse = false;
124 Вызывает Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); })
131 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148159"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590902::__anon78df14590a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 127 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590902::__anon78df14590a02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 127–130

```
126 Захват лямбды — [this, &bReceivedResponse]
128 Записывает в bReceivedResponse значение true
129 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
```

<a id="sym-148160"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 135 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02
```

Лямбда AST с фрагментами · строки 135–196

```
134 Захват лямбды — [this]
136 Вызывает BeforeEach([this] { const FConcertReplication_ChangeStream_Request StreamChange { .StreamsToAdd = { StreamData_FloatOnly } }; Client1->GetClientReplicationManager().ChangeStream(StreamChange); Client1->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }); Client2->GetClientReplicationManager().ChangeStream(StreamChange); })
146 Вызывает It("When request tries to give client 2 authority, the request fails", [this] { FConcertReplication_PutState_Request Request; Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); bool bReceivedResponse = false; Client1->GetClientReplicationManager().PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::AuthorityConflict); TestEqual(TEXT("AuthorityErrors.Num()"), Response.AuthorityChangeConflicts.Num(), 1); TestClientHasConflictWith(Response, Client2->GetEndpointId(), Client1->GetEndpointId()); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
163 Вызывает It("When request removes authority from client 1 and gives it to client 2, the request succeeds", [this] { FConcertReplication_PutState_Request Request; Request.NewAuthorityState.Add(Client1->GetEndpointId(), {}); Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
180 Вызывает It("When request changes client 1's stream so it no longer overlaps with client 2, and gives client 2 authority, the request succeeds", [this] { FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Client1->GetEndpointId(), { .Streams { StreamData_VectorOnly } }); Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } }); bool bReceivedResponse = false; Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
```

<a id="sym-148161"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 137 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590c02
```

Лямбда AST · строки 137–144

```
136 Захват лямбды — [this]
138 Объявляет — const FConcertReplication_ChangeStream_Request StreamChange { .StreamsToAdd = { StreamData_FloatOnly } };
140 Вызывает Client1->GetClientReplicationManager().ChangeStream(StreamChange)
141 Вызывает Client1->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject })
143 Вызывает Client2->GetClientReplicationManager().ChangeStream(StreamChange)
```

<a id="sym-148162"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 147 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590d02
```

Лямбда AST · строки 147–161

```
146 Захват лямбды — [this]
148 Объявляет — FConcertReplication_PutState_Request Request;
149 Вызывает Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } })
151 Объявляет — bool bReceivedResponse = false;
152 Вызывает Client1->GetClientReplicationManager().PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::AuthorityConflict); TestEqual(TEXT("AuthorityErrors.Num()"), Response.AuthorityChangeConflicts.Num(), 1); TestClientHasConflictWith(Response, Client2->GetEndpointId(), Client1->GetEndpointId()); })
160 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148163"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590d02::__anon78df14590e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 154 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590d02::__anon78df14590e02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 154–159

```
153 Захват лямбды — [this, &bReceivedResponse]
155 Записывает в bReceivedResponse значение true
156 Вызывает TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::AuthorityConflict)
157 Вызывает TestEqual(TEXT("AuthorityErrors.Num()"), Response.AuthorityChangeConflicts.Num(), 1)
158 Вызывает TestClientHasConflictWith(Response, Client2->GetEndpointId(), Client1->GetEndpointId())
```

<a id="sym-148164"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 164 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590f02
```

Лямбда AST · строки 164–178

```
163 Захват лямбды — [this]
165 Объявляет — FConcertReplication_PutState_Request Request;
166 Вызывает Request.NewAuthorityState.Add(Client1->GetEndpointId(), {})
167 Вызывает Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } })
169 Объявляет — bool bReceivedResponse = false;
170 Вызывает Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); })
177 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148165"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590f02::__anon78df14591002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 173 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14590f02::__anon78df14591002(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [this, &bReceivedResponse]
174 Записывает в bReceivedResponse значение true
175 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
```

<a id="sym-148166"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14591102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 181 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14591102
```

Лямбда AST с фрагментами · строки 181–195

```
180 Захват лямбды — [this]
182 Объявляет — FConcertReplication_PutState_Request Request;
183 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), { .Streams { StreamData_VectorOnly } })
184 Вызывает Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } })
186 Объявляет — bool bReceivedResponse = false;
187 Вызывает Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); })
194 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148167"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14591102::__anon78df14591202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 190 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14590b02::__anon78df14591102::__anon78df14591202(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [this, &bReceivedResponse]
191 Записывает в bReceivedResponse значение true
192 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
```

<a id="sym-148168"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 199 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591302
```

Лямбда AST с фрагментами · строки 199–218

```
198 Захват лямбды — [this]
200 Объявляет — FConcertReplication_PutState_Request Request;
201 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), { .Streams { StreamData } })
202 Вызывает Request.NewStreams.Add(Client2->GetEndpointId(), { .Streams { StreamData } })
203 Вызывает Request.NewAuthorityState.Add(Client1->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } })
204 Вызывает Request.NewAuthorityState.Add(Client2->GetEndpointId(), { { FConcertObjectInStreamID{ StreamId, ObjectReplicator->TestObject } } })
206 Объявляет — bool bReceivedResponse = false;
207 Вызывает Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::AuthorityConflict); TestEqual(TEXT("AuthorityErrors.Num()"), Response.AuthorityChangeConflicts.Num(), 2); TestClientHasConflictWith(Response, Client1->GetEndpointId(), Client2->GetEndpointId()); TestClientHasConflictWith(Response, Client2->GetEndpointId(), Client1->GetEndpointId()); })
217 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148169"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591302::__anon78df14591402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 210 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591302::__anon78df14591402(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 210–216

```
209 Захват лямбды — [this, &bReceivedResponse]
211 Записывает в bReceivedResponse значение true
212 Вызывает TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::AuthorityConflict)
213 Вызывает TestEqual(TEXT("AuthorityErrors.Num()"), Response.AuthorityChangeConflicts.Num(), 2)
214 Вызывает TestClientHasConflictWith(Response, Client1->GetEndpointId(), Client2->GetEndpointId())
215 Вызывает TestClientHasConflictWith(Response, Client2->GetEndpointId(), Client1->GetEndpointId())
```

<a id="sym-148170"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 221 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591502
```

Лямбда AST · строки 221–234

```
220 Захват лямбды — [this]
222 Объявляет — FConcertReplication_PutState_Request Request;
223 Вызывает Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject)
225 Объявляет — bool bReceivedResponse = false;
226 Вызывает Client1->GetClientReplicationManager() .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::MuteError); })
233 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148171"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591502::__anon78df14591602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 229 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591502::__anon78df14591602(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — [this, &bReceivedResponse]
230 Записывает в bReceivedResponse значение true
231 Вызывает TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::MuteError)
```

<a id="sym-148172"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 236 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591702
```

Лямбда AST · строки 236–251

```
235 Захват лямбды — [this]
237 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager();
238 Вызывает ReplicationManager.ChangeStream({ .StreamsToAdd = { StreamData } })
240 Объявляет — FConcertReplication_PutState_Request Request;
241 Вызывает Request.NewStreams.Add(Client1->GetEndpointId())
242 Вызывает Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject)
243 Объявляет — bool bReceivedResponse = false;
244 Вызывает ReplicationManager.PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::MuteError); })
250 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148173"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591702::__anon78df14591802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 246 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591702::__anon78df14591802(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 246–249

```
245 Захват лямбды — [this, &bReceivedResponse]
247 Записывает в bReceivedResponse значение true
248 Вызывает TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::MuteError)
```

<a id="sym-148174"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 253 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591902
```

Лямбда AST · строки 253–267

```
252 Захват лямбды — [this]
254 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager();
256 Объявляет — FConcertReplication_PutState_Request Request;
257 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), {{ StreamData }})
258 Вызывает Request.MuteChange.ObjectsToMute.Add(ObjectReplicator->TestObject)
259 Объявляет — bool bReceivedResponse = false;
260 Вызывает ReplicationManager.PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); })
266 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148175"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591902::__anon78df14591a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 262 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591902::__anon78df14591a02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 262–265

```
261 Захват лямбды — [this, &bReceivedResponse]
263 Записывает в bReceivedResponse значение true
264 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
```

<a id="sym-148176"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 270 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591b02
```

Лямбда AST · строки 270–284

```
269 Захват лямбды — [this]
271 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client1->GetClientReplicationManager();
273 Объявляет — FConcertReplication_PutState_Request Request;
274 Вызывает Request.NewStreams.Add(Client1->GetEndpointId(), { .Streams= { FConcertReplicationStream{} } })
275 Объявляет — bool bReceivedResponse = false;
276 Вызывает ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::StreamError); })
283 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
```

<a id="sym-148177"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591b02::__anon78df14591c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateRejection.spec.cpp, строка 279 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateRejectionSpec::Define::__anon78df14591b02::__anon78df14591c02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 279–282

```
278 Захват лямбды — [this, &bReceivedResponse]
280 Записывает в bReceivedResponse значение true
281 Вызывает TestEqual(TEXT("Response code"), Response.ResponseCode, EConcertReplicationPutStateResponseCode::StreamError)
```

<a id="sym-148178"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 21 · prototype

```
UE::ConcertSyncTests::Replication::ChangeClients::END_DEFINE_SPEC(FPutStateSyncControlSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148179"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 26 · function

```
void UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define()
```

AST · строки 26–183

```
28 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); Sender = &Server->ConnectClient(); Receiver = &Server->ConnectClient(); StreamData = ObjectReplicator->CreateStream(StreamId); Sender->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId)); Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject }); // Make sure that we've set up the test correctly: Sender should now have sync control. const bool bHasSyncControl = ReplicationManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("bHasSyncControl"), bHasSyncControl); })
46 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
52 Вызывает Describe("When client puts empty state", [this] { const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); const FConcertReplication_PutState_Request Request { .NewStreams = { { Sender->GetEndpointId(), {} }} }; bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; // The change should not show up in the response because the client should predict that it does not have any more sync control. return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; }; It("Response contains no sync control change", [this, RunTest]() { RunTest() .Next([this](FConcertReplication_PutState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); }); It("Local client cache thinks it has no sync control", [this, RunTest] { RunTest(); TestEqual(TEXT("No sync control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 0); }); })
87 Вызывает Describe("When client's put request retains sync control", [this] { const auto RunTest = [this](bool bTakeAuthority) { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Sender->GetEndpointId()).Streams.Add(ObjectReplicator->CreateStream(StreamId)); if (bTakeAuthority) { Request.NewAuthorityState.Add(Sender->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject }); } bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; }; It("Response contains no sync control change (specify authority: true)", [this, RunTest]() { RunTest(true) .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); }); It("Response contains no sync control change (specify authority: false)", [this, RunTest]() { RunTest(true) .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); }); It("Local client cache thinks it has sync control (specify authority: true)", [this, RunTest] { RunTest(true); // The client should have predicted that it no longer has sync control. TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 1); TestTrue(TEXT("Has Sync Control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject })); }); It("Local client cache thinks it has sync control (specify authority: false)", [this, RunTest] { RunTest(false); // The client should have predicted that it no longer has sync control. TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 1); TestTrue(TEXT("Has Sync Control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject })); }); })
148 Вызывает Describe("When client has sync control and removes object", [this] { const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); const FConcertReplication_PutState_Request Request { .NewStreams = { { Sender->GetEndpointId(), {}} } }; bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; }; It("Response contains no sync control change", [this, RunTest] { RunTest() .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); }); It("Local client cache does not think it has sync control", [this, RunTest] { RunTest(); // The client should have predicted that it no longer has sync control. TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 0); }); })
```

<a id="sym-148180"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 29 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740102
```

Лямбда AST · строки 29–45

```
28 Захват лямбды — [this]
30 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
31 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
32 Записывает в Sender значение &Server->ConnectClient()
33 Записывает в Receiver значение &Server->ConnectClient()
35 Записывает в StreamData значение ObjectReplicator->CreateStream(StreamId)
36 Вызывает Sender->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId))
37 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
39 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
40 Вызывает ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject })
43 Объявляет — const bool bHasSyncControl = ReplicationManager.GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject });
44 Вызывает TestTrue(TEXT("bHasSyncControl"), bHasSyncControl)
```

<a id="sym-148181"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 47 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740202
```

Лямбда AST · строки 47–50

```
46 Захват лямбды — [this]
48 Вызывает Server.Reset()
49 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148182"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 53 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302
```

Лямбда AST · строки 53–85

```
52 Захват лямбды — [this]
54 Объявляет — const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); const FConcertReplication_PutState_Request Request { .NewStreams = { { Sender->GetEndpointId(), {} }} }; bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; // The change should not show up in the response because the client should predict that it does not have any more sync control. return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; };
72 Вызывает It("Response contains no sync control change", [this, RunTest]() { RunTest() .Next([this](FConcertReplication_PutState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); })
80 Вызывает It("Local client cache thinks it has no sync control", [this, RunTest] { RunTest(); TestEqual(TEXT("No sync control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 0); })
```

<a id="sym-148183"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 55 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740402()
```

Лямбда AST · строки 55–70

```
54 Захват лямбды — [this]
56 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
58 Объявляет — const FConcertReplication_PutState_Request Request { .NewStreams = { { Sender->GetEndpointId(), {} }} };
59 Объявляет — bool bReceivedResponse = false;
60 Объявляет — TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; // The change should not show up in the response because the client should predict that it does not have any more sync control. return Response; });
68 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
69 Возвращает Future
```

<a id="sym-148184"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740402::__anon2b5269740502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 63 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740402::__anon2b5269740502(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 63–67

```
62 Захват лямбды — [this, &bReceivedResponse]
64 Записывает в bReceivedResponse значение true
66 Возвращает Response
```

<a id="sym-148185"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 73 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740602()
```

Лямбда AST · строки 73–79

```
72 Захват лямбды — [this, RunTest]
74 Вызывает RunTest() .Next([this](FConcertReplication_PutState_Response&& Response) { TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); })
```

<a id="sym-148186"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740602::__anon2b5269740702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 76 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740602::__anon2b5269740702(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this]
77 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0)
```

<a id="sym-148187"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 81 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740302::__anon2b5269740802
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — [this, RunTest]
82 Вызывает RunTest()
83 Вызывает TestEqual(TEXT("No sync control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 0)
```

<a id="sym-148188"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 88 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902
```

Лямбда AST · строки 88–146

```
87 Захват лямбды — [this]
89 Объявляет — const auto RunTest = [this](bool bTakeAuthority) { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); FConcertReplication_PutState_Request Request; Request.NewStreams.Add(Sender->GetEndpointId()).Streams.Add(ObjectReplicator->CreateStream(StreamId)); if (bTakeAuthority) { Request.NewAuthorityState.Add(Sender->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject }); } bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; };
111 Вызывает It("Response contains no sync control change (specify authority: true)", [this, RunTest]() { RunTest(true) .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); })
120 Вызывает It("Response contains no sync control change (specify authority: false)", [this, RunTest]() { RunTest(true) .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); })
130 Вызывает It("Local client cache thinks it has sync control (specify authority: true)", [this, RunTest] { RunTest(true); // The client should have predicted that it no longer has sync control. TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 1); TestTrue(TEXT("Has Sync Control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject })); })
138 Вызывает It("Local client cache thinks it has sync control (specify authority: false)", [this, RunTest] { RunTest(false); // The client should have predicted that it no longer has sync control. TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 1); TestTrue(TEXT("Has Sync Control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject })); })
```

<a id="sym-148189"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 90 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740a02(bool bTakeAuthority)
```

Лямбда AST · строки 90–109

```
89 Захват лямбды — [this]
91 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
93 Объявляет — FConcertReplication_PutState_Request Request;
94 Вызывает Request.NewStreams.Add(Sender->GetEndpointId()).Streams.Add(ObjectReplicator->CreateStream(StreamId))
95 Если (bTakeAuthority)
97   Вызывает Request.NewAuthorityState.Add(Sender->GetEndpointId()).Objects.Add({ StreamId, ObjectReplicator->TestObject })
99 Объявляет — bool bReceivedResponse = false;
100 Объявляет — TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; return Response; });
107 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
108 Возвращает Future
```

<a id="sym-148190"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740a02::__anon2b5269740b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 103 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740a02::__anon2b5269740b02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [this, &bReceivedResponse]
104 Записывает в bReceivedResponse значение true
105 Возвращает Response
```

<a id="sym-148191"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 112 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740c02()
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — [this, RunTest]
113 Вызывает RunTest(true) .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); })
```

<a id="sym-148192"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740c02::__anon2b5269740d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 115 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740c02::__anon2b5269740d02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [this]
117 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0)
```

<a id="sym-148193"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 121 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740e02()
```

Лямбда AST · строки 121–128

```
120 Захват лямбды — [this, RunTest]
122 Вызывает RunTest(true) .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); })
```

<a id="sym-148194"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740e02::__anon2b5269740f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 124 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269740e02::__anon2b5269740f02(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [this]
126 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0)
```

<a id="sym-148195"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269741002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 131 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269741002
```

Лямбда AST · строки 131–137

```
130 Захват лямбды — [this, RunTest]
132 Вызывает RunTest(true)
135 Вызывает TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 1)
136 Вызывает TestTrue(TEXT("Has Sync Control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject }))
```

<a id="sym-148196"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269741102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 139 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269740902::__anon2b5269741102
```

Лямбда AST · строки 139–145

```
138 Захват лямбды — [this, RunTest]
140 Вызывает RunTest(false)
143 Вызывает TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 1)
144 Вызывает TestTrue(TEXT("Has Sync Control"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Contains({ StreamId, ObjectReplicator->TestObject }))
```

<a id="sym-148197"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 149 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202
```

Лямбда AST · строки 149–182

```
148 Захват лямбды — [this]
150 Объявляет — const auto RunTest = [this]() { IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager(); const FConcertReplication_PutState_Request Request { .NewStreams = { { Sender->GetEndpointId(), {}} } }; bool bReceivedResponse = false; TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; return Response; }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); return Future; };
166 Вызывает It("Response contains no sync control change", [this, RunTest] { RunTest() .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); }); })
175 Вызывает It("Local client cache does not think it has sync control", [this, RunTest] { RunTest(); // The client should have predicted that it no longer has sync control. TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 0); })
```

<a id="sym-148198"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 151 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741302()
```

Лямбда AST · строки 151–164

```
150 Захват лямбды — [this]
152 Объявляет — IConcertClientReplicationManager& ReplicationManager = Sender->GetClientReplicationManager();
153 Объявляет — const FConcertReplication_PutState_Request Request { .NewStreams = { { Sender->GetEndpointId(), {}} } };
154 Объявляет — bool bReceivedResponse = false;
155 Объявляет — TFuture<FConcertReplication_PutState_Response> Future = ReplicationManager .PutClientState(Request) .Next([this, &bReceivedResponse](FConcertReplication_PutState_Response&& Response) { bReceivedResponse = true; return Response; });
162 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
163 Возвращает Future
```

<a id="sym-148199"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741302::__anon2b5269741402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 158 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741302::__anon2b5269741402(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [this, &bReceivedResponse]
159 Записывает в bReceivedResponse значение true
160 Возвращает Response
```

<a id="sym-148200"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 167 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741502
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [this, RunTest]
168 Вызывает RunTest() .Next([this](FConcertReplication_PutState_Response&& Response) { // The client is expected tp predict that it no longer has sync control. TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0); })
```

<a id="sym-148201"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741502::__anon2b5269741602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 170 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741502::__anon2b5269741602(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 170–173

```
169 Захват лямбды — [this]
172 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 0)
```

<a id="sym-148202"></a>

## UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/PutState/PutStateSyncControl.spec.cpp, строка 176 · function

```
UE::ConcertSyncTests::Replication::ChangeClients::FPutStateSyncControlSpec::Define::__anon2b5269741202::__anon2b5269741702
```

Лямбда AST · строки 176–181

```
175 Захват лямбды — [this, RunTest]
177 Вызывает RunTest()
180 Вызывает TestEqual(TEXT("GetSyncControlledObjects().Num()"), Sender->GetClientReplicationManager().GetSyncControlledObjects().Num(), 0)
```

<a id="sym-148203"></a>

## UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 23 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest(const FString & Parameters)
```

AST · строки 23–93

```
26 Вызывает SetUpClientAndServer()
29 Объявляет — ConcertSyncCore::FFullObjectFormat SerializeObject;
30 Объявляет — const TOptional<FConcertSessionSerializedPayload> Payload = SerializeObject.CreateReplicationEvent(*TestObject, [](const FArchiveSerializedPropertyChain* Chain, const FProperty& Property) { return true; });
34 Если (!Payload)
36   Вызывает AddError(TEXT("Faild to create payload"))
37   Возвращает false
40 Объявляет — FConcertReplication_ObjectReplicationEvent ObjectReplicationEvent;
41 Записывает в ObjectReplicationEvent.ReplicatedObject значение TestObject
42 Записывает в ObjectReplicationEvent.SerializedPayload значение *Payload
43 Объявляет — FConcertReplication_StreamReplicationEvent ReplicationEvent;
44 Записывает в ReplicationEvent.StreamId значение SenderStreamId
45 Вызывает ReplicationEvent.ReplicatedObjects.Add(ObjectReplicationEvent)
46 Объявляет — FConcertReplication_BatchReplicationEvent ReplicationBatchEvent;
47 Вызывает ReplicationBatchEvent.Streams.Add(ReplicationEvent)
50 Объявляет — bool bHasServerReceivedData = false;
51 Объявляет — auto OnServerReceive = [this, &bHasServerReceivedData](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) mutable { if (bHasServerReceivedData) { AddError(TEXT("Server was expected to receive data exactly once!")); } bHasServerReceivedData = true; };
59 Объявляет — auto OnClientReceive = [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) mutable { AddError(TEXT("Server sent data from non-authorative client to receiving client!")); };
63 Вызывает ServerSession->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(OnServerReceive)
64 Вызывает Client_Receiver->ClientSessionMock->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(OnClientReceive)
65 Объявляет — const FGuid ServerSessionId { 0, 0, 0, 0};
68 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("Concert.Replication.LogReceivedObjects"));
69 Если (ConsoleVariable)
73   Вызывает AddExpectedError(TEXT("Rejected 1 object change"))
74   Объявляет — bool bValue;
75   Вызывает ConsoleVariable->GetValue(bValue)
76   Вызывает ConsoleVariable->Set(true)
79   Вызывает Client_Sender->ClientSessionMock->SendCustomEvent(ReplicationBatchEvent, { ServerSessionId }, EConcertMessageFlags::ReliableOrdered)
80   Вызывает TickServer()
81   Вызывает TestTrue(TEXT("Server received replication event from non-authorative client"), bHasServerReceivedData)
83   Вызывает ConsoleVariable->Set(bValue)
85 Иначе
87   Вызывает Client_Sender->ClientSessionMock->SendCustomEvent(ReplicationBatchEvent, { ServerSessionId }, EConcertMessageFlags::ReliableOrdered)
88   Вызывает TickServer()
89   Вызывает TestTrue(TEXT("Server received replication event from non-authorative client"), bHasServerReceivedData)
92 Возвращает true
```

<a id="sym-148204"></a>

## UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest::__anon565cfb100102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 31 · function

```
UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest::__anon565cfb100102(const FArchiveSerializedPropertyChain* Chain, const FProperty& Property)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Возвращает true
```

<a id="sym-148205"></a>

## UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest::__anon565cfb100202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 52 · function

```
UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest::__anon565cfb100202(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [this, &bHasServerReceivedData]
53 Если (bHasServerReceivedData)
55   Вызывает AddError(TEXT("Server was expected to receive data exactly once!"))
57 Записывает в bHasServerReceivedData значение true
```

<a id="sym-148206"></a>

## UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest::__anon565cfb100302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 60 · function

```
UE::ConcertSyncTests::Replication::Authority::FRejectUnauthorativeClientTest::RunTest::__anon565cfb100302(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Вызывает AddError(TEXT("Server sent data from non-authorative client to receiving client!"))
```

<a id="sym-148207"></a>

## UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 97 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest(const FString & Parameters)
```

AST · строки 97–173

```
100 Объявляет — const UObject* UnusedTestObject = GetDefault<UTestReflectionObject>();
101 Объявляет — const FSoftObjectPath TestObjectPath { UnusedTestObject };
103 Объявляет — const FGuid SenderStreamId = FGuid::NewGuid();
104 Объявляет — const FGuid ReceiverStreamId = SenderStreamId;
105 Записывает в SenderArgs значение CreateHandshakeArgsFrom(*UnusedTestObject, SenderStreamId)
106 Записывает в ReceiverArgs значение SenderArgs
108 Вызывает SetUpClientAndServer()
111 Объявляет — bool bSenderReceivedResponse = false;
112 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObjectPath }) .Next([this, &bSenderReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderReceivedResponse = true; TestEqual(TEXT("No rejection taking authority"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
119 Вызывает TickClient(Client_Sender)
120 Вызывает TickServer()
121 Вызывает TestTrue(TEXT("Sender received response to take authority"), bSenderReceivedResponse)
124 Объявляет — bool bReceiverReceivedResponse = false;
125 Вызывает ClientReplicationManager_Receiver->TakeAuthorityOver({ TestObjectPath }) .Next([this, &TestObjectPath, &ReceiverStreamId, &bReceiverReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bReceiverReceivedResponse = true; TestEqual(TEXT("Rejected because Sender already has authority"), Response.RejectedObjects.Num(), 1); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); if (const FConcertStreamArray* RejectedStreams = Response.RejectedObjects.Find(TestObjectPath)) { TestEqual(TEXT("1 stream rejected"), RejectedStreams->StreamIds.Num(), 1); TestTrue(TEXT("Rejected streams contains stream registered by receiver client"), RejectedStreams->StreamIds.Contains(ReceiverStreamId)); } else { AddError(TEXT("Expected rejected stream array for TestObjectPath")); } })
142 Вызывает TickClient(Client_Receiver)
143 Вызывает TickServer()
144 Вызывает TestTrue(TEXT("Receiver received rejection response"), bReceiverReceivedResponse)
147 Записывает в bSenderReceivedResponse значение false
148 Вызывает ClientReplicationManager_Sender->ReleaseAuthorityOf({ TestObjectPath }) .Next([this, &bSenderReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderReceivedResponse = true; TestEqual(TEXT("No rejection releasing object"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
155 Вызывает TickClient(Client_Sender)
156 Вызывает TickServer()
157 Вызывает TestTrue(TEXT("Sender received response releasing object"), bSenderReceivedResponse)
160 Записывает в bReceiverReceivedResponse значение false
161 Вызывает ClientReplicationManager_Receiver->TakeAuthorityOver({ TestObjectPath }) .Next([this, &bReceiverReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bReceiverReceivedResponse = true; TestEqual(TEXT("No rejection because the object should not be released"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
168 Вызывает TickClient(Client_Receiver)
169 Вызывает TickServer()
170 Вызывает TestTrue(TEXT("Receiver received response taking authority"), bReceiverReceivedResponse)
172 Возвращает true
```

<a id="sym-148208"></a>

## UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 114 · function

```
UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100402(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 114–118

```
113 Захват лямбды — [this, &bSenderReceivedResponse]
115 Записывает в bSenderReceivedResponse значение true
116 Вызывает TestEqual(TEXT("No rejection taking authority"), Response.RejectedObjects.Num(), 0)
117 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148209"></a>

## UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 127 · function

```
UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100502(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 127–141

```
126 Захват лямбды — [this, &TestObjectPath, &ReceiverStreamId, &bReceiverReceivedResponse]
128 Записывает в bReceiverReceivedResponse значение true
129 Вызывает TestEqual(TEXT("Rejected because Sender already has authority"), Response.RejectedObjects.Num(), 1)
130 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
132 Если (const FConcertStreamArray* RejectedStreams = Response.RejectedObjects.Find(TestObjectPath))
134   Вызывает TestEqual(TEXT("1 stream rejected"), RejectedStreams->StreamIds.Num(), 1)
135   Вызывает TestTrue(TEXT("Rejected streams contains stream registered by receiver client"), RejectedStreams->StreamIds.Contains(ReceiverStreamId))
137 Иначе
139   Вызывает AddError(TEXT("Expected rejected stream array for TestObjectPath"))
```

<a id="sym-148210"></a>

## UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 150 · function

```
UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100602(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 150–154

```
149 Захват лямбды — [this, &bSenderReceivedResponse]
151 Записывает в bSenderReceivedResponse значение true
152 Вызывает TestEqual(TEXT("No rejection releasing object"), Response.RejectedObjects.Num(), 0)
153 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148211"></a>

## UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 163 · function

```
UE::ConcertSyncTests::Replication::Authority::FAuthorityIsMutallyExclusiveTest::RunTest::__anon565cfb100702(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 163–167

```
162 Захват лямбды — [this, &bReceiverReceivedResponse]
164 Записывает в bReceiverReceivedResponse значение true
165 Вызывает TestEqual(TEXT("No rejection because the object should not be released"), Response.RejectedObjects.Num(), 0)
166 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148212"></a>

## UE::ConcertSyncTests::Replication::Authority::FCannotTakeAuthorityOverUnregisteredObjectsTest::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 177 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FCannotTakeAuthorityOverUnregisteredObjectsTest::RunTest(const FString & Parameters)
```

AST · строки 177–215

```
182 Вызывает SetUpClientAndServer()
185 Объявляет — bool bReceivedResponse = false;
186 Объявляет — const FSoftObjectPath SomePath(GetDefault<UTestReflectionObject>());
187 Объявляет — const FGuid StreamId = FGuid::NewGuid();
188 Объявляет — FConcertReplication_ChangeAuthority_Request Request;
189 Вызывает Request.TakeAuthority.Add(SomePath, FConcertStreamArray{ .StreamIds = { StreamId } })
191 Вызывает ClientReplicationManager_Sender->RequestAuthorityChange(Request) .Next([this, &bReceivedResponse, &SomePath, &StreamId](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bReceivedResponse = true; TestTrue(TEXT("Cannot take authority over unregistered object"), Response.RejectedObjects.Contains(SomePath)); TestEqual(TEXT("Rejected exactly 1 object"), Response.RejectedObjects.Num(), 1); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); if (const FConcertStreamArray* RejectedStreams = Response.RejectedObjects.Find(SomePath)) { TestEqual(TEXT("1 stream rejected"), RejectedStreams->StreamIds.Num(), 1); TestTrue(TEXT("Rejected streams contains stream registered by sender client"), RejectedStreams->StreamIds.Contains(StreamId)); } else { AddError(TEXT("Expected rejected stream array for SomePath")); } })
211 Вызывает SimulateSenderToReceiver()
212 Вызывает TestTrue(TEXT("Authority request was answered"), bReceivedResponse)
214 Возвращает true
```

<a id="sym-148213"></a>

## UE::ConcertSyncTests::Replication::Authority::FCannotTakeAuthorityOverUnregisteredObjectsTest::RunTest::__anon565cfb100802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 193 · function

```
UE::ConcertSyncTests::Replication::Authority::FCannotTakeAuthorityOverUnregisteredObjectsTest::RunTest::__anon565cfb100802(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 193–208

```
192 Захват лямбды — [this, &bReceivedResponse, &SomePath, &StreamId]
194 Записывает в bReceivedResponse значение true
195 Вызывает TestTrue(TEXT("Cannot take authority over unregistered object"), Response.RejectedObjects.Contains(SomePath))
196 Вызывает TestEqual(TEXT("Rejected exactly 1 object"), Response.RejectedObjects.Num(), 1)
197 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
199 Если (const FConcertStreamArray* RejectedStreams = Response.RejectedObjects.Find(SomePath))
201   Вызывает TestEqual(TEXT("1 stream rejected"), RejectedStreams->StreamIds.Num(), 1)
202   Вызывает TestTrue(TEXT("Rejected streams contains stream registered by sender client"), RejectedStreams->StreamIds.Contains(StreamId))
204 Иначе
206   Вызывает AddError(TEXT("Expected rejected stream array for SomePath"))
```

<a id="sym-148214"></a>

## UE::ConcertSyncTests::Replication::Authority::FClientLeavingReplicationSessionLosesAuthority::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 219 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FClientLeavingReplicationSessionLosesAuthority::RunTest(const FString & Parameters)
```

AST · строки 219–261

```
222 Объявляет — const UObject* UnusedTestObject = GetDefault<UTestReflectionObject>();
223 Объявляет — const FSoftObjectPath TestObjectPath { UnusedTestObject };
224 Записывает в SenderArgs значение CreateHandshakeArgsFrom(*UnusedTestObject)
225 Записывает в ReceiverArgs значение SenderArgs
227 Вызывает SetUpClientAndServer()
230 Объявляет — bool bSenderReceivedResponse = false;
231 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObjectPath }) .Next([this, &bSenderReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderReceivedResponse = true; TestEqual(TEXT("No rejection taking authority (sender)"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
238 Вызывает TickClient(Client_Sender)
239 Вызывает TickServer()
240 Вызывает TestTrue(TEXT("Sender received response to take authority"), bSenderReceivedResponse)
243 Вызывает ClientReplicationManager_Sender->LeaveReplicationSession()
244 Вызывает TickClient(Client_Sender)
245 Вызывает TickServer()
248 Объявляет — bool bReceiverReceivedResponse = false;
249 Вызывает ClientReplicationManager_Receiver->TakeAuthorityOver({ TestObjectPath }) .Next([this, &bReceiverReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bReceiverReceivedResponse = true; TestEqual(TEXT("No rejection taking authority (receiver)"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
256 Вызывает TickClient(Client_Receiver)
257 Вызывает TickServer()
258 Вызывает TestTrue(TEXT("Receiver received response to take authority"), bReceiverReceivedResponse)
260 Возвращает true
```

<a id="sym-148215"></a>

## UE::ConcertSyncTests::Replication::Authority::FClientLeavingReplicationSessionLosesAuthority::RunTest::__anon565cfb100902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 233 · function

```
UE::ConcertSyncTests::Replication::Authority::FClientLeavingReplicationSessionLosesAuthority::RunTest::__anon565cfb100902(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 233–237

```
232 Захват лямбды — [this, &bSenderReceivedResponse]
234 Записывает в bSenderReceivedResponse значение true
235 Вызывает TestEqual(TEXT("No rejection taking authority (sender)"), Response.RejectedObjects.Num(), 0)
236 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148216"></a>

## UE::ConcertSyncTests::Replication::Authority::FClientLeavingReplicationSessionLosesAuthority::RunTest::__anon565cfb100a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 251 · function

```
UE::ConcertSyncTests::Replication::Authority::FClientLeavingReplicationSessionLosesAuthority::RunTest::__anon565cfb100a02(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 251–255

```
250 Захват лямбды — [this, &bReceiverReceivedResponse]
252 Записывает в bReceiverReceivedResponse значение true
253 Вызывает TestEqual(TEXT("No rejection taking authority (receiver)"), Response.RejectedObjects.Num(), 0)
254 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148217"></a>

## UE::ConcertSyncTests::Replication::Authority::FClientLeavingConcertSessionLosesAuthority::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 265 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FClientLeavingConcertSessionLosesAuthority::RunTest(const FString & Parameters)
```

AST · строки 265–307

```
268 Объявляет — const UObject* UnusedTestObject = GetDefault<UTestReflectionObject>();
269 Объявляет — const FSoftObjectPath TestObjectPath { UnusedTestObject };
270 Записывает в SenderArgs значение CreateHandshakeArgsFrom(*UnusedTestObject)
271 Записывает в ReceiverArgs значение SenderArgs
273 Вызывает SetUpClientAndServer()
276 Объявляет — bool bSenderReceivedResponse = false;
277 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObjectPath }) .Next([this, &bSenderReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderReceivedResponse = true; TestEqual(TEXT("No rejection taking authority (sender)"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
284 Вызывает TickClient(Client_Sender)
285 Вызывает TickServer()
286 Вызывает TestTrue(TEXT("Sender received response to take authority"), bSenderReceivedResponse)
289 Вызывает Client_Sender->ClientSessionMock->Disconnect()
290 Вызывает TickClient(Client_Sender)
291 Вызывает TickServer()
294 Объявляет — bool bReceiverReceivedResponse = false;
295 Вызывает ClientReplicationManager_Receiver->TakeAuthorityOver({ TestObjectPath }) .Next([this, &bReceiverReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bReceiverReceivedResponse = true; TestEqual(TEXT("No rejection taking authority (receiver)"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
302 Вызывает TickClient(Client_Receiver)
303 Вызывает TickServer()
304 Вызывает TestTrue(TEXT("Receiver received response to take authority"), bReceiverReceivedResponse)
306 Возвращает true
```

<a id="sym-148218"></a>

## UE::ConcertSyncTests::Replication::Authority::FClientLeavingConcertSessionLosesAuthority::RunTest::__anon565cfb100b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 279 · function

```
UE::ConcertSyncTests::Replication::Authority::FClientLeavingConcertSessionLosesAuthority::RunTest::__anon565cfb100b02(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 279–283

```
278 Захват лямбды — [this, &bSenderReceivedResponse]
280 Записывает в bSenderReceivedResponse значение true
281 Вызывает TestEqual(TEXT("No rejection taking authority (sender)"), Response.RejectedObjects.Num(), 0)
282 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148219"></a>

## UE::ConcertSyncTests::Replication::Authority::FClientLeavingConcertSessionLosesAuthority::RunTest::__anon565cfb100c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 297 · function

```
UE::ConcertSyncTests::Replication::Authority::FClientLeavingConcertSessionLosesAuthority::RunTest::__anon565cfb100c02(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 297–301

```
296 Захват лямбды — [this, &bReceiverReceivedResponse]
298 Записывает в bReceiverReceivedResponse значение true
299 Вызывает TestEqual(TEXT("No rejection taking authority (receiver)"), Response.RejectedObjects.Num(), 0)
300 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148220"></a>

## UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityUpdatesClientBridge::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 315 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityUpdatesClientBridge::RunTest(const FString & Parameters)
```

AST · строки 315–351

```
318 Вызывает SetUpClientAndServer()
321 Вызывает TestEqual(TEXT("No tracked objects"), BridgeMock_Sender->TrackedObjects.Num(), 0)
322 Объявляет — bool bSenderReceivedTakeResponse = false;
323 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObject }) .Next([this, &bSenderReceivedTakeResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderReceivedTakeResponse = true; TestEqual(TEXT("No rejection taking authority"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
330 Вызывает TestTrue(TEXT("Sender received response taking authority"), bSenderReceivedTakeResponse)
333 Вызывает TestEqual(TEXT("Tracked exactly 1 object"), BridgeMock_Sender->TrackedObjects.Num(), 1)
334 Вызывает TestTrue(TEXT("Tracked TestObject"), BridgeMock_Sender->TrackedObjects.Contains(TestObject))
337 Объявляет — bool bSenderReceivedReleaseResponse = false;
338 Вызывает ClientReplicationManager_Sender->ReleaseAuthorityOf({ TestObject }) .Next([this, &bSenderReceivedReleaseResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderReceivedReleaseResponse = true; TestEqual(TEXT("No rejection releasing authority"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
345 Вызывает TestTrue(TEXT("Sender received response releasing authority"), bSenderReceivedReleaseResponse)
348 Вызывает TestEqual(TEXT("Removed tracked object"), BridgeMock_Sender->TrackedObjects.Num(), 0)
350 Возвращает true
```

<a id="sym-148221"></a>

## UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityUpdatesClientBridge::RunTest::__anon565cfb100d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 325 · function

```
UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityUpdatesClientBridge::RunTest::__anon565cfb100d02(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 325–329

```
324 Захват лямбды — [this, &bSenderReceivedTakeResponse]
326 Записывает в bSenderReceivedTakeResponse значение true
327 Вызывает TestEqual(TEXT("No rejection taking authority"), Response.RejectedObjects.Num(), 0)
328 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148222"></a>

## UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityUpdatesClientBridge::RunTest::__anon565cfb100e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 340 · function

```
UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityUpdatesClientBridge::RunTest::__anon565cfb100e02(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [this, &bSenderReceivedReleaseResponse]
341 Записывает в bSenderReceivedReleaseResponse значение true
342 Вызывает TestEqual(TEXT("No rejection releasing authority"), Response.RejectedObjects.Num(), 0)
343 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148223"></a>

## UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityTimeoutRetainsServerState::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 357 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FChangingAuthorityTimeoutRetainsServerState::RunTest(const FString & Parameters)
```

AST · строки 357–369

```
360 Вызывает SetUpClientAndServer()
361 Вызывает ServerSession->SetTestFlags(EServerSessionTestingFlags::AllowRequestTimeouts)
363 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObject })
364 Вызывает ServerSession->UnregisterCustomRequestHandler<FConcertReplication_ChangeAuthority_Request>()
365 Вызывает ClientReplicationManager_Sender->ReleaseAuthorityOf({ TestObject })
367 Вызывает TestTrue(TEXT("Timed out ReleaseAuthorityOf reverted local server prediction"), ClientReplicationManager_Sender->GetClientOwnedObjects().Contains(TestObject))
368 Возвращает true
```

<a id="sym-148224"></a>

## UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::FTestGroundTruth

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 385 · function

```
UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::FTestGroundTruth(const FConcertBaseStreamInfo & RequestingClientStream,const FConcertBaseStreamInfo & ExistingClientStream,bool bRequestingClientHasAuthority,bool bExistingClientHasAuthority)
```

AST · строки 385–390

```
386 Инициализирует — : RequestingClientStream(RequestingClientStream) , ExistingClientStream(ExistingClientStream) , bRequestingClientHasAuthority(bRequestingClientHasAuthority) , bExistingClientHasAuthority(bExistingClientHasAuthority)
390 Пустое тело функции.
```

<a id="sym-148225"></a>

## UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::ForEachStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 392 · function

```
void UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::ForEachStream(const FGuid & ClientEndpointId,TFunctionRef<EBreakBehavior (const FGuid & StreamId,const FConcertObjectReplicationMap & ReplicationMap)> Callback) const
```

AST · строки 392–402

```
394 Если (ClientEndpointId == RequestingClientId)
396   Вызывает Callback(RequestingClientStream.Identifier, RequestingClientStream.ReplicationMap)
398 Если (ClientEndpointId == ExistingClientId)
400   Вызывает Callback(ExistingClientStream.Identifier, ExistingClientStream.ReplicationMap)
```

<a id="sym-148226"></a>

## UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::ForEachClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 404 · function

```
void UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::ForEachClient(TFunctionRef<EBreakBehavior (const FGuid & ClientEndpointId)> Callback) const
```

AST · строки 404–414

```
406 Если (bRequestingClientHasAuthority && Callback(RequestingClientId) == EBreakBehavior::Break)
408   Завершает вызов без значения
410 Если (bExistingClientHasAuthority)
412   Вызывает Callback(ExistingClientId)
```

<a id="sym-148227"></a>

## UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::HasAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 416 · function

```
bool UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::FTestGroundTruth::HasAuthority(const FGuid & ClientId,const FGuid & StreamId,const FSoftObjectPath & ObjectPath) const
```

AST · строки 416–421

```
418 Объявляет — const bool bRequestor = ClientId == RequestingClientId && RequestingClientStream.Identifier == StreamId && bRequestingClientHasAuthority;
419 Объявляет — const bool bExisting = ClientId == ExistingClientId && ExistingClientStream.Identifier == StreamId && bExistingClientHasAuthority;
420 Возвращает bRequestor || bExisting
```

<a id="sym-148228"></a>

## UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::MakeStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 424 · function

```
FConcertBaseStreamInfo UE::ConcertSyncTests::Replication::Authority::ConflictEnumerationComponent::MakeStream(const FGuid & StreamId,const FSoftObjectPath ObjectPath,TSet<FConcertPropertyChain> Properties)
```

AST · строки 424–431

```
426 Объявляет — FConcertObjectReplicationMap ExistingReplicationMap;
427 Объявляет — const FConcertPropertySelection Selection{ Properties};
428 Вызывает ExistingReplicationMap.ReplicatedObjects.Add(ObjectPath, { {}, Selection })
429 Объявляет — const FConcertBaseStreamInfo ExistingClientStream { StreamId, ExistingReplicationMap };
430 Возвращает ExistingClientStream
```

<a id="sym-148229"></a>

## UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 436 · function

```
bool UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest(const FString & Parameters)
```

AST · строки 436–516

```
438 Объявляет — using namespace ConflictEnumerationComponent;
439 Объявляет — using namespace ConcertSyncCore::Replication::AuthorityConflictUtils;
440 Объявляет — constexpr FGuid TestStreamId { 0, 0, 0, 1};
441 Объявляет — const FSoftObjectPath ObjectPath(TEXT("/Game/World.World:PersistentLevel.StaticMeshActor0"));
443 Объявляет — FConcertPropertyChain Float = *FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("Float") });
444 Объявляет — FConcertPropertyChain Vector = *FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("Vector") });
445 Объявляет — FConcertPropertyChain VectorX = *FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("Vector"), TEXT("X") });
446 Объявляет — const FConcertBaseStreamInfo ClientStream_Empty = MakeStream(TestStreamId, ObjectPath, {});
447 Объявляет — const FConcertBaseStreamInfo ClientStream_FloatOnly = MakeStream(TestStreamId, ObjectPath, { Float });
448 Объявляет — const FConcertBaseStreamInfo ClientStream_VectorOnly = MakeStream(TestStreamId, ObjectPath, { Vector, VectorX });
453 Объявляет — const FTestGroundTruth GroundTruth { ClientStream_Empty, ClientStream_FloatOnly, false, true };
455 Объявляет — int32 NumCalls = 0;
456 Объявляет — const EAuthorityConflict FloatConflict = EnumerateAuthorityConflicts(RequestingClientId, ObjectPath, { Float }, GroundTruth, [this, &TestStreamId, &Float, &NumCalls](const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty) { ++NumCalls; TestEqual(TEXT("Float conflict > Client"), ClientId, ExistingClientId); TestEqual(TEXT("Float conflict > Stream"), StreamId, TestStreamId); TestEqual(TEXT("Float conflict > Property"), Float, ConflictingProperty); return EBreakBehavior::Continue; });
465 Вызывает TestTrue(TEXT("1 Float overlaps"), FloatConflict == EAuthorityConflict::Conflict)
466 Вызывает TestEqual(TEXT("1 Float > Exactly 1 conflicting property"), NumCalls, 1)
468 Объявляет — const EAuthorityConflict VectorConflict = EnumerateAuthorityConflicts(RequestingClientId, ObjectPath, { Vector, VectorX }, GroundTruth, [this](const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty) { AddError(TEXT("No conflict expected")); return EBreakBehavior::Continue; });
474 Вызывает TestTrue(TEXT("1 Vector does not overlap"), VectorConflict == EAuthorityConflict::Allowed)
480 Объявляет — const FTestGroundTruth GroundTruth { ClientStream_Empty, ClientStream_FloatOnly, false, false };
481 Объявляет — const EAuthorityConflict FloatConflict = EnumerateAuthorityConflicts(RequestingClientId, ObjectPath, { Float }, GroundTruth, [this](const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty) { AddError(TEXT("No conflict expected")); return EBreakBehavior::Continue; });
487 Вызывает TestTrue(TEXT("2 Float does not overlap"), FloatConflict == EAuthorityConflict::Allowed)
488 Объявляет — const EAuthorityConflict VectorConflict = EnumerateAuthorityConflicts(RequestingClientId, ObjectPath, { Vector, VectorX }, GroundTruth, [this](const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty) { AddError(TEXT("No conflict expected")); return EBreakBehavior::Continue; });
494 Вызывает TestTrue(TEXT("2 Vector overlaps"), VectorConflict == EAuthorityConflict::Allowed)
500 Объявляет — const FTestGroundTruth GroundTruth { ClientStream_FloatOnly, ClientStream_VectorOnly, true, true };
501 Объявляет — int32 NumCalls = 0;
502 Объявляет — const EAuthorityConflict FloatConflict = EnumerateAuthorityConflicts(RequestingClientId, ObjectPath, { Float, Vector, VectorX }, GroundTruth, [this, &TestStreamId, &Vector, &VectorX, &NumCalls](const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty) { ++NumCalls; TestEqual(TEXT("Float conflict > Client"), ClientId, ExistingClientId); TestEqual(TEXT("Float conflict > Stream"), StreamId, TestStreamId); TestTrue(TEXT("Correct roperty"), Vector == ConflictingProperty || VectorX == ConflictingProperty); return EBreakBehavior::Continue; });
511 Вызывает TestTrue(TEXT("3 Float overlaps"), FloatConflict == EAuthorityConflict::Conflict)
512 Вызывает TestEqual(TEXT("3 Float > Exactly 2 conflicting properties"), NumCalls, 2)
515 Возвращает true
```

<a id="sym-148230"></a>

## UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb100f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 458 · function

```
UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb100f02(const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty)
```

Лямбда AST · строки 458–464

```
457 Захват лямбды — [this, &TestStreamId, &Float, &NumCalls]
459 Операция — ++NumCalls
460 Вызывает TestEqual(TEXT("Float conflict > Client"), ClientId, ExistingClientId)
461 Вызывает TestEqual(TEXT("Float conflict > Stream"), StreamId, TestStreamId)
462 Вызывает TestEqual(TEXT("Float conflict > Property"), Float, ConflictingProperty)
463 Возвращает EBreakBehavior::Continue
```

<a id="sym-148231"></a>

## UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 470 · function

```
UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101002(const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty)
```

Лямбда AST · строки 470–473

```
469 Захват лямбды — [this]
471 Вызывает AddError(TEXT("No conflict expected"))
472 Возвращает EBreakBehavior::Continue
```

<a id="sym-148232"></a>

## UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 483 · function

```
UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101102(const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty)
```

Лямбда AST · строки 483–486

```
482 Захват лямбды — [this]
484 Вызывает AddError(TEXT("No conflict expected"))
485 Возвращает EBreakBehavior::Continue
```

<a id="sym-148233"></a>

## UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 490 · function

```
UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101202(const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty)
```

Лямбда AST · строки 490–493

```
489 Захват лямбды — [this]
491 Вызывает AddError(TEXT("No conflict expected"))
492 Возвращает EBreakBehavior::Continue
```

<a id="sym-148234"></a>

## UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationAuthorityTests.cpp, строка 504 · function

```
UE::ConcertSyncTests::Replication::Authority::FConflictEnumerationComponenTests::RunTest::__anon565cfb101302(const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertyChain& ConflictingProperty)
```

Лямбда AST · строки 504–510

```
503 Захват лямбды — [this, &TestStreamId, &Vector, &VectorX, &NumCalls]
505 Операция — ++NumCalls
506 Вызывает TestEqual(TEXT("Float conflict > Client"), ClientId, ExistingClientId)
507 Вызывает TestEqual(TEXT("Float conflict > Stream"), StreamId, TestStreamId)
508 Вызывает TestTrue(TEXT("Correct roperty"), Vector == ConflictingProperty || VectorX == ConflictingProperty)
509 Возвращает EBreakBehavior::Continue
```

<a id="sym-148235"></a>

## UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationHandshakeTests.cpp, строка 25 · function

```
bool UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest(const FString & Parameters)
```

AST · строки 25–123

```
27 Объявляет — using namespace ConcertSyncClient::TestInterface;
28 Объявляет — using namespace ConcertSyncServer::TestInterface;
29 Объявляет — using namespace ConcertSyncClient::Replication;
30 Объявляет — using namespace ConcertSyncServer::Replication;
31 Объявляет — const FSoftObjectPath PathToSomeActorComponent(TEXT("/Game/Map.Map:PersistentLevel.StaticMeshActor0.StaticMeshComponent0"));
32 Объявляет — const FConcertPropertyChain ForcedLodModelProperty = *FConcertPropertyChain::CreateFromPath(*UStaticMeshComponent::StaticClass(), { TEXT("ForcedLodModel") });
33 Объявляет — const FConcertPropertyChain MinLODProperty = *FConcertPropertyChain::CreateFromPath(*UStaticMeshComponent::StaticClass(), { TEXT("MinLOD") });
38 Вызывает InitServer()
39 Объявляет — const TSharedPtr<IConcertServerSession>& ServerSession = GetServerSessionMock();
40 Объявляет — FReplicationWorkspaceEmptyMock WorkspaceEmptyMock;
41 Объявляет — const TSharedRef<IConcertServerReplicationManager> ServerReplicationManager = CreateServerReplicationManager(ServerSession.ToSharedRef(), WorkspaceEmptyMock);
44 Объявляет — FClientInfo& Client = ConnectClient();
45 Объявляет — const TSharedRef<IConcertClientReplicationBridge> BridgeMock = MakeShared<FConcertClientReplicationBridgeMock>();
46 Объявляет — const TSharedPtr<IConcertClientSession>& ClientSession = Client.ClientSessionMock;
47 Объявляет — const TSharedRef<IConcertClientReplicationManager> ClientReplicationManager_Primary = CreateClientReplicationManager(ClientSession.ToSharedRef(), BridgeMock.Get());
48 Объявляет — FClientInfo& Client_Secondary = ConnectClient();
49 Объявляет — const TSharedRef<IConcertClientReplicationBridge> BridgeMock_Secondary = MakeShared<FConcertClientReplicationBridgeMock>();
50 Объявляет — const TSharedPtr<IConcertClientSession>& ClientSession_Secondary = Client_Secondary.ClientSessionMock;
51 Объявляет — const TSharedRef<IConcertClientReplicationManager> ClientReplicationManager_Secondary = CreateClientReplicationManager(ClientSession_Secondary.ToSharedRef(), BridgeMock_Secondary.Get());
54 Объявляет — FConcertReplicationStream StreamDescription;
55 Объявляет — FConcertReplicatedObjectInfo StaticMeshComponentInfo;
56 Записывает в StaticMeshComponentInfo.ClassPath значение UStaticMeshComponent::StaticClass()
57 Вызывает StaticMeshComponentInfo.PropertySelection.ReplicatedProperties.Add(ForcedLodModelProperty)
58 Вызывает StreamDescription.BaseDescription.ReplicationMap.ReplicatedObjects.Add(PathToSomeActorComponent, StaticMeshComponentInfo)
60 Объявляет — FConcertReplicationStream DuplicateStreamDescription = StreamDescription;
61 Записывает в DuplicateStreamDescription.BaseDescription.Identifier значение FGuid::NewGuid()
63 Объявляет — FConcertReplicationStream InvalidClassStreamDescription = StreamDescription;
64 Объявляет — FConcertReplicatedObjectInfo MissingClassInfo = StaticMeshComponentInfo;
65 Вызывает MissingClassInfo.ClassPath.Reset()
66 Вызывает InvalidClassStreamDescription.BaseDescription.ReplicationMap.ReplicatedObjects.Add(PathToSomeActorComponent, MissingClassInfo)
76 Вызывает ClientReplicationManager_Primary->JoinReplicationSession({ { StreamDescription, StreamDescription } }) .Next([&](const FJoinReplicatedSessionResult& Result) { TestTrue(TEXT("Cannot contain stream ID twice"), Result.ErrorCode == EJoinReplicationErrorCode::DuplicateStreamId); })
82 Вызывает ClientReplicationManager_Primary->JoinReplicationSession({ { InvalidClassStreamDescription } }) .Next([&](const FJoinReplicatedSessionResult& Result) { TestTrue(TEXT("Cannot contain null classes"), Result.ErrorCode == EJoinReplicationErrorCode::InvalidClass); })
91 Вызывает ClientReplicationManager_Primary->JoinReplicationSession({ { StreamDescription } }) .Next([&](const FJoinReplicatedSessionResult& Result) { TestTrue(TEXT("Join with valid args"), Result.ErrorCode == EJoinReplicationErrorCode::Success); })
97 Вызывает AddExpectedError(TEXT("JoinReplicationSession requested while already in a session"), EAutomationExpectedErrorFlags::Contains)
98 Вызывает ClientReplicationManager_Primary->JoinReplicationSession({ { StreamDescription } }) .Next([&](const FJoinReplicatedSessionResult& Result) { TestTrue(TEXT("Cannot join twice"), Result.ErrorCode == EJoinReplicationErrorCode::AlreadyInSession); })
104 Вызывает ClientReplicationManager_Primary->LeaveReplicationSession()
105 Вызывает ClientReplicationManager_Primary->JoinReplicationSession({ { StreamDescription } }) .Next([&](const FJoinReplicatedSessionResult& Result) { TestTrue(TEXT("Re-join session"), Result.ErrorCode == EJoinReplicationErrorCode::Success); })
115 Объявляет — FConcertReplicationStream DuplicateProperties = StreamDescription;
116 Вызывает ClientReplicationManager_Secondary->JoinReplicationSession({ { StreamDescription } }) .Next([&](const FJoinReplicatedSessionResult& Result) { TestTrue(TEXT("2nd client can overlap stream identifier and properties of 1st client"), Result.ErrorCode == EJoinReplicationErrorCode::Success); })
122 Возвращает true
```

<a id="sym-148236"></a>

## UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationHandshakeTests.cpp, строка 78 · function

```
UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0102(const FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&]
79 Вызывает TestTrue(TEXT("Cannot contain stream ID twice"), Result.ErrorCode == EJoinReplicationErrorCode::DuplicateStreamId)
```

<a id="sym-148237"></a>

## UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationHandshakeTests.cpp, строка 84 · function

```
UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0202(const FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [&]
85 Вызывает TestTrue(TEXT("Cannot contain null classes"), Result.ErrorCode == EJoinReplicationErrorCode::InvalidClass)
```

<a id="sym-148238"></a>

## UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationHandshakeTests.cpp, строка 93 · function

```
UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0302(const FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [&]
94 Вызывает TestTrue(TEXT("Join with valid args"), Result.ErrorCode == EJoinReplicationErrorCode::Success)
```

<a id="sym-148239"></a>

## UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationHandshakeTests.cpp, строка 100 · function

```
UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0402(const FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&]
101 Вызывает TestTrue(TEXT("Cannot join twice"), Result.ErrorCode == EJoinReplicationErrorCode::AlreadyInSession)
```

<a id="sym-148240"></a>

## UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationHandshakeTests.cpp, строка 107 · function

```
UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0502(const FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&]
108 Вызывает TestTrue(TEXT("Re-join session"), Result.ErrorCode == EJoinReplicationErrorCode::Success)
```

<a id="sym-148241"></a>

## UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationHandshakeTests.cpp, строка 118 · function

```
UE::ConcertSyncTests::Replication::Handshake::FJoinHandshakeTest::RunTest::__anond42f8e2e0602(const FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&]
119 Вызывает TestTrue(TEXT("2nd client can overlap stream identifier and properties of 1st client"), Result.ErrorCode == EJoinReplicationErrorCode::Success)
```

<a id="sym-148242"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedSetupSet

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 26 · function

```
void UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedSetupSet(FSendReceiveObjectTestBase & Test)
```

AST · строки 26–37

```
28 Вызывает Test.SetUpClientAndServer()
29 Вызывает Test.ClientReplicationManager_Sender->TakeAuthorityOver({ Test.TestObject }) .Next([&Test](FConcertReplication_ChangeAuthority_Response&& Response) { if (!Response.RejectedObjects.IsEmpty()) { Test.AddError(TEXT("Failed to take authority")); } })
```

<a id="sym-148243"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedSetupSet::__anon707122540102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 31 · function

```
UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedSetupSet::__anon707122540102(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 31–36

```
30 Захват лямбды — [&Test]
32 Если (!Response.RejectedObjects.IsEmpty())
34   Вызывает Test.AddError(TEXT("Failed to take authority"))
```

<a id="sym-148244"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedRunSendReceiveTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 40 · function

```
void UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedRunSendReceiveTest(FSendReceiveObjectTestBase & Test,EPropertyTestFlags PropertyTestFlags=EPropertyTestFlags::All,EPropertyTestFlags PropertySendFlags=EPropertyTestFlags::All)
```

AST · строки 40–73

```
46 Объявляет — bool bHasServerReceivedData = false;
47 Объявляет — bool bHasClientReceivedData = false;
48 Объявляет — auto OnServerReceive = [&Test, &bHasServerReceivedData](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) mutable { if (bHasServerReceivedData) { Test.AddError(TEXT("Server was expected to receive data exactly once!")); } bHasServerReceivedData = true; };
56 Объявляет — auto OnClientReceive = [&Test, &bHasClientReceivedData](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) mutable { if (bHasClientReceivedData) { Test.AddError(TEXT("Client 2 was expected to receive data exactly once!")); } bHasClientReceivedData = true; };
64 Вызывает Test.SimulateSendObjectToReceiver(OnServerReceive, OnClientReceive, PropertySendFlags )
70 Вызывает Test.TestTrue(TEXT("Server received replication event"), bHasServerReceivedData)
71 Вызывает Test.TestTrue(TEXT("Client 2 received replication event"), bHasClientReceivedData)
72 Вызывает Test.TestEqualTestValues(*Test.TestObject, PropertyTestFlags)
```

<a id="sym-148245"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedRunSendReceiveTest::__anon707122540202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 49 · function

```
UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedRunSendReceiveTest::__anon707122540202(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 49–55

```
48 Захват лямбды — [&Test, &bHasServerReceivedData]
50 Если (bHasServerReceivedData)
52   Вызывает Test.AddError(TEXT("Server was expected to receive data exactly once!"))
54 Записывает в bHasServerReceivedData значение true
```

<a id="sym-148246"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedRunSendReceiveTest::__anon707122540302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 57 · function

```
UE::ConcertSyncTests::Replication::SendReceiveFlow::SharedRunSendReceiveTest::__anon707122540302(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 57–63

```
56 Захват лямбды — [&Test, &bHasClientReceivedData]
58 Если (bHasClientReceivedData)
60   Вызывает Test.AddError(TEXT("Client 2 was expected to receive data exactly once!"))
62 Записывает в bHasClientReceivedData значение true
```

<a id="sym-148247"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::ChangeStreamToSendingVectorOnly

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 76 · function

```
void UE::ConcertSyncTests::Replication::SendReceiveFlow::ChangeStreamToSendingVectorOnly(FSendReceiveObjectTestBase & Test)
```

AST · строки 76–93

```
78 Объявляет — FConcertPropertySelection VectorOnlySelection;
79 Объявляет — const TOptional<FConcertPropertyChain> VectorPropertyChain = FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("Vector") });
80 Вызывает VectorOnlySelection.ReplicatedProperties.Add(*VectorPropertyChain)
82 Объявляет — FConcertReplication_ChangeStream_Request Request;
83 Вызывает Request.ObjectsToPut.Add(FConcertObjectInStreamID{ Test.SenderStreamId, Test.TestObject }, FConcertReplication_ChangeStream_PutObject{ VectorOnlySelection })
84 Объявляет — bool bReceivedChangeStreamResponse = false;
85 Вызывает Test.ClientReplicationManager_Sender->ChangeStream(Request) .Next([&Test, &bReceivedChangeStreamResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedChangeStreamResponse = true; Test.TestTrue(TEXT("Changed Stream"), Response.IsSuccess()); Test.TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
92 Вызывает Test.TestTrue(TEXT("Received change stream response"), bReceivedChangeStreamResponse)
```

<a id="sym-148248"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::ChangeStreamToSendingVectorOnly::__anon707122540402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 87 · function

```
UE::ConcertSyncTests::Replication::SendReceiveFlow::ChangeStreamToSendingVectorOnly::__anon707122540402(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 87–91

```
86 Захват лямбды — [&Test, &bReceivedChangeStreamResponse]
88 Записывает в bReceivedChangeStreamResponse значение true
89 Вызывает Test.TestTrue(TEXT("Changed Stream"), Response.IsSuccess())
90 Вызывает Test.TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148249"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::FSendReceiveFlowTests::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 97 · function

```
bool UE::ConcertSyncTests::Replication::SendReceiveFlow::FSendReceiveFlowTests::RunTest(const FString & Parameters)
```

AST · строки 97–102

```
99 Вызывает SharedSetupSet(*this)
100 Вызывает SharedRunSendReceiveTest(*this)
101 Возвращает true
```

<a id="sym-148250"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::FSendCDOValuesOnSingleStream::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 106 · function

```
bool UE::ConcertSyncTests::Replication::SendReceiveFlow::FSendCDOValuesOnSingleStream::RunTest(const FString & Parameters)
```

AST · строки 106–111

```
108 Вызывает SharedSetupSet(*this)
109 Вызывает SharedRunSendReceiveTest(*this, EPropertyTestFlags::All | EPropertyTestFlags::SendCDOValues, EPropertyTestFlags::All | EPropertyTestFlags::SendCDOValues)
110 Возвращает true
```

<a id="sym-148251"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::FSplitSendReceiveObjectTest::FSplitSendReceiveObjectTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 117 · function

```
UE::ConcertSyncTests::Replication::SendReceiveFlow::FSplitSendReceiveObjectTest::FSplitSendReceiveObjectTest(const FString & InName,const bool bInComplexTask)
```

AST · строки 117–119

```
118 Инициализирует — : FSendReceiveObjectTestBase(InName, bInComplexTask)
119 Пустое тело функции.
```

<a id="sym-148252"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::FSplitSendReceiveObjectTest::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 127 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::SendReceiveFlow::FSplitSendReceiveObjectTest::CreateSenderArgs()
```

AST · строки 127–152

```
129 Объявляет — ConcertSyncClient::Replication::FJoinReplicatedSessionArgs SenderJoinArgs;
130 Объявляет — const UClass& TestClass = *TestObject->GetClass();
132 Объявляет — FConcertReplicatedObjectInfo FloatProperties {&TestClass};
133 Вызывает FloatProperties.PropertySelection.ReplicatedProperties.Add(*FConcertPropertyChain::CreateFromPath(TestClass, { GET_MEMBER_NAME_CHECKED(UTestReflectionObject, Float) }))
134 Объявляет — FConcertReplicatedObjectInfo VectorProperties { &TestClass };
135 Вызывает VectorProperties.PropertySelection.ReplicatedProperties.Add(*FConcertPropertyChain::CreateFromPath(TestClass, { GET_MEMBER_NAME_CHECKED(UTestReflectionObject, Vector) }))
137 Объявляет — FConcertReplicationStream FloatStream;
138 Записывает в FloatStream.BaseDescription.Identifier значение FloatStreamId
139 Вызывает FloatStream.BaseDescription.ReplicationMap.ReplicatedObjects.Add(TestObject, FloatProperties)
141 Записывает в FloatStream.BaseDescription.FrequencySettings.Defaults.ReplicationMode значение EConcertObjectReplicationMode::Realtime
143 Объявляет — FConcertReplicationStream VectorStream;
144 Записывает в VectorStream.BaseDescription.Identifier значение VectorStreamId
145 Вызывает VectorStream.BaseDescription.ReplicationMap.ReplicatedObjects.Add(TestObject, VectorProperties)
147 Записывает в VectorStream.BaseDescription.FrequencySettings.Defaults.ReplicationMode значение EConcertObjectReplicationMode::Realtime
149 Вызывает SenderJoinArgs.Streams.Add(FloatStream)
150 Вызывает SenderJoinArgs.Streams.Add(VectorStream)
151 Возвращает SenderJoinArgs
```

<a id="sym-148253"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::FSplitSendReceiveObjectTest::GetSenderStreamIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 154 · function

```
TSet<FGuid> UE::ConcertSyncTests::Replication::SendReceiveFlow::FSplitSendReceiveObjectTest::GetSenderStreamIds() const
```

AST · строки 154–154

```
154 Возвращает { FloatStreamId, VectorStreamId }
```

<a id="sym-148254"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::FSendReceiveMultiStreamSameObjectTests::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 160 · function

```
bool UE::ConcertSyncTests::Replication::SendReceiveFlow::FSendReceiveMultiStreamSameObjectTests::RunTest(const FString & Parameters)
```

AST · строки 160–165

```
162 Вызывает SharedSetupSet(*this)
163 Вызывает SharedRunSendReceiveTest(*this)
164 Возвращает true
```

<a id="sym-148255"></a>

## UE::ConcertSyncTests::Replication::SendReceiveFlow::FUpdateStreamWhileSendingUpdatesSentProperties::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationSendReceiveTests.cpp, строка 169 · function

```
bool UE::ConcertSyncTests::Replication::SendReceiveFlow::FUpdateStreamWhileSendingUpdatesSentProperties::RunTest(const FString & Parameters)
```

AST · строки 169–181

```
172 Вызывает SharedSetupSet(*this)
173 Вызывает SharedRunSendReceiveTest(*this)
176 Вызывает ChangeStreamToSendingVectorOnly(*this)
177 Вызывает SharedRunSendReceiveTest(*this, EPropertyTestFlags::Vector)
179 Вызывает TestEqualDifferentValues(*TestObject, EPropertyTestFlags::Float)
180 Возвращает true
```

<a id="sym-148256"></a>

## UE::ConcertSyncClient::TestInterface::CreateClientReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationTestInterface.h, строка 27 · prototype

```
TSharedRef<IConcertClientReplicationManager> UE::ConcertSyncClient::TestInterface::CreateClientReplicationManager(TSharedRef<IConcertClientSession> InLiveSession,IConcertClientReplicationBridge & InBridge UE_LIFETIMEBOUND,EConcertSyncSessionFlags SessionFlags=EConcertSyncSessionFlags::Default_MultiUserSession)
```

Реализация для этой записи пока не установлена.

<a id="sym-148257"></a>

## UE::ConcertSyncClient::TestInterface::CreateClientReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationTestInterface.h, строка 33 · prototype

```
TSharedRef<IConcertClientReplicationBridge> UE::ConcertSyncClient::TestInterface::CreateClientReplicationBridge()
```

Реализация для этой записи пока не установлена.

<a id="sym-148258"></a>

## UE::ConcertSyncServer::TestInterface::CreateServerReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationTestInterface.h, строка 38 · prototype

```
TSharedRef<Replication::IConcertServerReplicationManager> UE::ConcertSyncServer::TestInterface::CreateServerReplicationManager(TSharedRef<IConcertServerSession> InLiveSession,Replication::IReplicationWorkspace & InWorkspace UE_LIFETIMEBOUND,EConcertSyncSessionFlags InSessionFlags=EConcertSyncSessionFlags::Default_MultiUserSession)
```

Реализация для этой записи пока не установлена.

<a id="sym-148259"></a>

## UE::ConcertSyncServer::TestInterface::CreateReplicationWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationTestInterface.h, строка 44 · prototype

```
TSharedRef<Replication::IReplicationWorkspace> UE::ConcertSyncServer::TestInterface::CreateReplicationWorkspace(FConcertSyncSessionDatabase & Database,TFunction<TOptional<FConcertSessionClientInfo> (const FGuid & EndpointId)> FindSessionClient,TFunction<bool (const FGuid & ClientId)> ShouldIgnoreClientActivityOnRestore)
```

Реализация для этой записи пока не установлена.

<a id="sym-148260"></a>

## UE::ConcertSyncTests::Replication::UI::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 27 · function

```
FReplicationClient & UE::ConcertSyncTests::Replication::UI::ConnectClient(const FString & DisplayName,const FString & DeviceName)
```

Границы Ctags · строки 27–32

```
29 Объявляет — FReplicationClient& CreatedClient = Server->ConnectClient({ .DeviceName = DeviceName, .DisplayName = DisplayName });
30 Вызывает SessionDatabase->SetEndpoint(CreatedClient.GetEndpointId(), { CreatedClient.GetClientInfo() })
31 Возвращает CreatedClient
```

<a id="sym-148261"></a>

## UE::ConcertSyncTests::Replication::UI::MakeExpectedData

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 34 · function

```
FConcertSyncReplicationPayload_LeaveReplication UE::ConcertSyncTests::Replication::UI::MakeExpectedData() const
```

AST · строки 34–34

```
34 Возвращает { .Streams = { Object->CreateStream(StreamId) } }
```

<a id="sym-148262"></a>

## UE::ConcertSyncTests::Replication::UI::GetClientSessionInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 35 · function

```
FConcertSessionClientInfo UE::ConcertSyncTests::Replication::UI::GetClientSessionInfo() const
```

AST · строки 35–35

```
35 Возвращает { Client->GetEndpointId(), Client->GetClientInfo() }
```

<a id="sym-148263"></a>

## UE::ConcertSyncTests::Replication::UI::MainDisplayName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 36 · function

```
FString UE::ConcertSyncTests::Replication::UI::MainDisplayName()
```

Возвращает результат TEXT с аргументами "PrimaryClientName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TEXT("PrimaryClientName")
```

<a id="sym-148264"></a>

## UE::ConcertSyncTests::Replication::UI::MainDeviceName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 37 · function

```
FString UE::ConcertSyncTests::Replication::UI::MainDeviceName()
```

Возвращает результат TEXT с аргументами "PrimaryMachine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("PrimaryMachine")
```

<a id="sym-148265"></a>

## UE::ConcertSyncTests::Replication::UI::SecondaryDeviceName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 38 · function

```
FString UE::ConcertSyncTests::Replication::UI::SecondaryDeviceName()
```

Возвращает результат TEXT с аргументами "SecondaryMachine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("SecondaryMachine")
```

<a id="sym-148266"></a>

## UE::ConcertSyncTests::Replication::UI::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 39 · prototype

```
UE::ConcertSyncTests::Replication::UI::END_DEFINE_SPEC(FReplicationWorkspaceSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148267"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 42 · function

```
void UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define()
```

AST · строки 42–162

```
44 Вызывает BeforeEach([this] { SessionDatabase = MakeUnique<FScopedSessionDatabase>(*this); const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; }; const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; }; ReplicationWorkspace = ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore); Object = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); Client = &ConnectClient(MainDisplayName(), MainDeviceName()); Client->JoinReplication(); })
61 Вызывает AfterEach([this] { ReplicationWorkspace.Reset(); SessionDatabase.Reset(); Server.Reset(); })
68 Вызывает It("ProduceClientLeaveReplicationActivity", [this] { const FConcertSyncReplicationPayload_LeaveReplication ExpectedData = MakeExpectedData(); const FGuid ClientId = Client->GetEndpointId(); const TOptional<int64> ActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(ClientId, ExpectedData); if (!ActivityId) { AddError(TEXT("Failed to create activity")); return; } FConcertSyncReplicationActivity Activity; if (!SessionDatabase->GetReplicationActivity(*ActivityId, Activity)) { AddError(TEXT("Activity not saved")); return; } FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = Activity.EventData.GetPayload(ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, ExpectedData); })
92 Вызывает Describe("GetLastLeaveReplicationActivityByClient", [this] { BeforeEach([this]() { const FGuid ClientId = Client->GetEndpointId(); ReplicationWorkspace->ProduceClientLeaveReplicationActivity(ClientId, MakeExpectedData()); }); It("Simple: Single endpoint", [this] { FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, MakeExpectedData()); }); It("When single client has changed device, use the latest data", [this] { const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), MainDeviceName()); FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient({ OtherClient.GetEndpointId(), OtherClient.GetClientInfo() }, ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, MakeExpectedData()); }); It("When there are 2 clients with same display name but different device names, use the data associated with the device name", [this] { const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), SecondaryDeviceName()); const FConcertSyncReplicationPayload_LeaveReplication OtherClientData { .Streams = { Object->CreateStream(SecondaryStreamId) } }; const TOptional<int64> OtherClientActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(OtherClient.GetEndpointId(), OtherClientData); FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, MakeExpectedData()); // This is already handled by the Payload case but we'll make sure
				TestTrue(TEXT("StreamId"), ActualData.Streams.Num() == 1 && ActualData.Streams[0].BaseDescription.Identifier == StreamId);
			});
			It ("When there are 2 clients with the same display and device name, use the latest data", [this]
			{
				const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), MainDeviceName());
				const FConcertSyncReplicationPayload_LeaveReplication OtherClientData { .Streams = { Object->CreateStream(SecondaryStreamId) } };
				const TOptional<int64> OtherClientActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(OtherClient.GetEndpointId(), OtherClientData);
				
				FConcertSyncReplicationPayload_LeaveReplication ActualData;
				const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData);
				TestTrue(TEXT("Got Data"), bGotData);
				TestEqual(TEXT("Payload"), ActualData, OtherClientData);
				// This is already handled by the Payload case but we'll make sure TestTrue(TEXT("StreamId"), ActualData.Streams.Num() == 1 && ActualData.Streams[0].BaseDescription.Identifier == SecondaryStreamId); }); })
146 Вызывает It("GetLeaveReplicationActivityById", [this] { const FConcertSyncReplicationPayload_LeaveReplication ExpectedData = MakeExpectedData(); const FGuid ClientId = Client->GetEndpointId(); const TOptional<int64> ActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(ClientId, ExpectedData); if (!ActivityId) { AddError(TEXT("Failed to create activity")); return; } FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLeaveReplicationEventById(*ActivityId, ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, ExpectedData); })
```

<a id="sym-148268"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 45 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0102
```

Лямбда AST · строки 45–60

```
44 Захват лямбды — [this]
46 Записывает в SessionDatabase значение MakeUnique<FScopedSessionDatabase>(*this)
47 Объявляет — const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; };
53 Объявляет — const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; };
54 Записывает в ReplicationWorkspace значение ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore)
56 Записывает в Object значение MakeUnique<FObjectTestReplicator>()
57 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
58 Записывает в Client значение &ConnectClient(MainDisplayName(), MainDeviceName())
59 Вызывает Client->JoinReplication()
```

<a id="sym-148269"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0102::__anon5d54625c0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 48 · function

```
TOptional<FConcertSessionClientInfo> UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0102::__anon5d54625c0202(const FGuid& EndpointId)
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — [this]
49 Объявляет — FConcertSessionClientInfo Info;
50 Объявляет — const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info);
51 Возвращает bFound ? Info : TOptional<FConcertSessionClientInfo>{}
```

<a id="sym-148270"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0102::__anon5d54625c0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 53 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0102::__anon5d54625c0302(const FGuid& EndpointId)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает false
```

<a id="sym-148271"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 62 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0402
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — [this]
63 Вызывает ReplicationWorkspace.Reset()
64 Вызывает SessionDatabase.Reset()
65 Вызывает Server.Reset()
```

<a id="sym-148272"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 69 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0502
```

Лямбда AST · строки 69–90

```
68 Захват лямбды — [this]
70 Объявляет — const FConcertSyncReplicationPayload_LeaveReplication ExpectedData = MakeExpectedData();
71 Объявляет — const FGuid ClientId = Client->GetEndpointId();
72 Объявляет — const TOptional<int64> ActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(ClientId, ExpectedData);
73 Если (!ActivityId)
75   Вызывает AddError(TEXT("Failed to create activity"))
76   Завершает вызов без значения
79 Объявляет — FConcertSyncReplicationActivity Activity;
80 Если (!SessionDatabase->GetReplicationActivity(*ActivityId, Activity))
82   Вызывает AddError(TEXT("Activity not saved"))
83   Завершает вызов без значения
86 Объявляет — FConcertSyncReplicationPayload_LeaveReplication ActualData;
87 Объявляет — const bool bGotData = Activity.EventData.GetPayload(ActualData);
88 Вызывает TestTrue(TEXT("Got Data"), bGotData)
89 Вызывает TestEqual(TEXT("Payload"), ActualData, ExpectedData)
```

<a id="sym-148273"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 93 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602
```

Лямбда AST · строки 93–144

```
92 Захват лямбды — [this]
94 Вызывает BeforeEach([this]() { const FGuid ClientId = Client->GetEndpointId(); ReplicationWorkspace->ProduceClientLeaveReplicationActivity(ClientId, MakeExpectedData()); })
100 Вызывает It("Simple: Single endpoint", [this] { FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, MakeExpectedData()); })
108 Вызывает It("When single client has changed device, use the latest data", [this] { const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), MainDeviceName()); FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient({ OtherClient.GetEndpointId(), OtherClient.GetClientInfo() }, ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, MakeExpectedData()); })
118 Вызывает It("When there are 2 clients with same display name but different device names, use the data associated with the device name", [this] { const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), SecondaryDeviceName()); const FConcertSyncReplicationPayload_LeaveReplication OtherClientData { .Streams = { Object->CreateStream(SecondaryStreamId) } }; const TOptional<int64> OtherClientActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(OtherClient.GetEndpointId(), OtherClientData); FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, MakeExpectedData()); // This is already handled by the Payload case but we'll make sure TestTrue(TEXT("StreamId"), ActualData.Streams.Num() == 1 && ActualData.Streams[0].BaseDescription.Identifier == StreamId); })
131 Вызывает It ("When there are 2 clients with the same display and device name, use the latest data", [this] { const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), MainDeviceName()); const FConcertSyncReplicationPayload_LeaveReplication OtherClientData { .Streams = { Object->CreateStream(SecondaryStreamId) } }; const TOptional<int64> OtherClientActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(OtherClient.GetEndpointId(), OtherClientData); FConcertSyncReplicationPayload_LeaveReplication ActualData; const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData); TestTrue(TEXT("Got Data"), bGotData); TestEqual(TEXT("Payload"), ActualData, OtherClientData); // This is already handled by the Payload case but we'll make sure TestTrue(TEXT("StreamId"), ActualData.Streams.Num() == 1 && ActualData.Streams[0].BaseDescription.Identifier == SecondaryStreamId); })
```

<a id="sym-148274"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 95 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0702()
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — [this]
96 Объявляет — const FGuid ClientId = Client->GetEndpointId();
97 Вызывает ReplicationWorkspace->ProduceClientLeaveReplicationActivity(ClientId, MakeExpectedData())
```

<a id="sym-148275"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 101 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0802
```

Лямбда AST · строки 101–107

```
100 Захват лямбды — [this]
102 Объявляет — FConcertSyncReplicationPayload_LeaveReplication ActualData;
103 Объявляет — const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData);
105 Вызывает TestTrue(TEXT("Got Data"), bGotData)
106 Вызывает TestEqual(TEXT("Payload"), ActualData, MakeExpectedData())
```

<a id="sym-148276"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 109 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0902
```

Лямбда AST · строки 109–116

```
108 Захват лямбды — [this]
110 Объявляет — const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), MainDeviceName());
112 Объявляет — FConcertSyncReplicationPayload_LeaveReplication ActualData;
113 Объявляет — const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient({ OtherClient.GetEndpointId(), OtherClient.GetClientInfo() }, ActualData);
114 Вызывает TestTrue(TEXT("Got Data"), bGotData)
115 Вызывает TestEqual(TEXT("Payload"), ActualData, MakeExpectedData())
```

<a id="sym-148277"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 119 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0a02
```

Лямбда AST · строки 119–130

```
118 Захват лямбды — [this]
120 Объявляет — const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), SecondaryDeviceName());
121 Объявляет — const FConcertSyncReplicationPayload_LeaveReplication OtherClientData { .Streams = { Object->CreateStream(SecondaryStreamId) } };
122 Объявляет — const TOptional<int64> OtherClientActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(OtherClient.GetEndpointId(), OtherClientData);
124 Объявляет — FConcertSyncReplicationPayload_LeaveReplication ActualData;
125 Объявляет — const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData);
126 Вызывает TestTrue(TEXT("Got Data"), bGotData)
127 Вызывает TestEqual(TEXT("Payload"), ActualData, MakeExpectedData())
129 Вызывает TestTrue(TEXT("StreamId"), ActualData.Streams.Num() == 1 && ActualData.Streams[0].BaseDescription.Identifier == StreamId)
```

<a id="sym-148278"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 132 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0602::__anon5d54625c0b02
```

Лямбда AST · строки 132–143

```
131 Захват лямбды — [this]
133 Объявляет — const FReplicationClient& OtherClient = ConnectClient(MainDisplayName(), MainDeviceName());
134 Объявляет — const FConcertSyncReplicationPayload_LeaveReplication OtherClientData { .Streams = { Object->CreateStream(SecondaryStreamId) } };
135 Объявляет — const TOptional<int64> OtherClientActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(OtherClient.GetEndpointId(), OtherClientData);
137 Объявляет — FConcertSyncReplicationPayload_LeaveReplication ActualData;
138 Объявляет — const bool bGotData = ReplicationWorkspace->GetLastLeaveReplicationActivityByClient(GetClientSessionInfo(), ActualData);
139 Вызывает TestTrue(TEXT("Got Data"), bGotData)
140 Вызывает TestEqual(TEXT("Payload"), ActualData, OtherClientData)
142 Вызывает TestTrue(TEXT("StreamId"), ActualData.Streams.Num() == 1 && ActualData.Streams[0].BaseDescription.Identifier == SecondaryStreamId)
```

<a id="sym-148279"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/ReplicationWorkspace.spec.cpp, строка 147 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationWorkspaceSpec::Define::__anon5d54625c0c02
```

Лямбда AST · строки 147–161

```
146 Захват лямбды — [this]
148 Объявляет — const FConcertSyncReplicationPayload_LeaveReplication ExpectedData = MakeExpectedData();
149 Объявляет — const FGuid ClientId = Client->GetEndpointId();
150 Объявляет — const TOptional<int64> ActivityId = ReplicationWorkspace->ProduceClientLeaveReplicationActivity(ClientId, ExpectedData);
151 Если (!ActivityId)
153   Вызывает AddError(TEXT("Failed to create activity"))
154   Завершает вызов без значения
157 Объявляет — FConcertSyncReplicationPayload_LeaveReplication ActualData;
158 Объявляет — const bool bGotData = ReplicationWorkspace->GetLeaveReplicationEventById(*ActivityId, ActualData);
159 Вызывает TestTrue(TEXT("Got Data"), bGotData)
160 Вызывает TestEqual(TEXT("Payload"), ActualData, ExpectedData)
```

<a id="sym-148280"></a>

## UE::ConcertSyncTests::Replication::ValidateLeaveActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 23 · function

```
void UE::ConcertSyncTests::Replication::ValidateLeaveActivity()
```

AST · строки 23–59

```
25 Если (WorkspaceMock->LastCall_ProduceClientLeaveReplicationActivity)
27   Объявляет — const auto[EndpointId, EventData] = *WorkspaceMock->LastCall_ProduceClientLeaveReplicationActivity;
28   Вызывает TestEqual(TEXT("EndpointId"), EndpointId, Client->GetEndpointId())
30   Вызывает TestEqual(TEXT("Streams.Num() == 1"), EventData.Streams.Num(), 1)
31   Если (EventData.Streams.Num() == 1)
33     Объявляет — const FConcertBaseStreamInfo& StreamInfo = EventData.Streams[0].BaseDescription;
34     Вызывает TestEqual(TEXT("StreamId"), StreamInfo.Identifier, SenderStreamId)
36     Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = StreamInfo.ReplicationMap.ReplicatedObjects.Find(ObjectReplicator->TestObject);
37     Если (ObjectInfo)
39       Вызывает TestEqual(TEXT("ReplicatedObjects.Num() == 1"),StreamInfo.ReplicationMap.ReplicatedObjects.Num(), 1)
40       Вызывает TestTrue(TEXT("Class correct"), ObjectInfo->ClassPath == ObjectReplicator->TestObject->GetClass())
42       Объявляет — const ConcertSyncClient::Replication::FJoinReplicatedSessionArgs SenderArgs = ObjectReplicator->CreateSenderArgs(SenderStreamId);
43       Объявляет — const FConcertPropertySelection& ExpectedProperties = SenderArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[ObjectReplicator->TestObject].PropertySelection;
44       Вызывает TestEqual(TEXT("Properties equal"), ObjectInfo->PropertySelection, ExpectedProperties)
46     Иначе
48       Вызывает AddError(TEXT("Replicated object not listed in stream"))
52   Вызывает TestEqual(TEXT("OwnedObjects.Num() == 1"), EventData.OwnedObjects.Num(), 1)
53   Вызывает TestTrue(TEXT("OwnedObjects contains owned object"), EventData.OwnedObjects.Contains(FConcertObjectInStreamID{ SenderStreamId, ObjectReplicator->TestObject }))
55 Иначе
57   Вызывает AddError(TEXT("No activity was produced"))
```

<a id="sym-148281"></a>

## UE::ConcertSyncTests::Replication::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 60 · prototype

```
UE::ConcertSyncTests::Replication::END_DEFINE_SPEC(FLeaveReplicationActivitySpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148282"></a>

## UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 63 · function

```
void UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define()
```

AST · строки 63–92

```
65 Вызывает BeforeEach([this] { WorkspaceMock = MakeShared<FReplicationWorkspaceCallInterceptorMock>(); ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef()); Client = &Server->ConnectClient(); Client->JoinReplication(ObjectReplicator->CreateSenderArgs(SenderStreamId)); Client->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }); })
75 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); WorkspaceMock.Reset(); })
82 Вызывает It("When leaving replication, an activity is produced", [this] { Client->LeaveReplication(); ValidateLeaveActivity(); })
87 Вызывает It("When disconnecting from the session, an activity is produced", [this] { Client->GetClientSessionMock()->Disconnect(); ValidateLeaveActivity(); })
```

<a id="sym-148283"></a>

## UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 66 · function

```
UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0102
```

Лямбда AST · строки 66–74

```
65 Захват лямбды — [this]
67 Записывает в WorkspaceMock значение MakeShared<FReplicationWorkspaceCallInterceptorMock>()
68 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
69 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef())
70 Записывает в Client значение &Server->ConnectClient()
72 Вызывает Client->JoinReplication(ObjectReplicator->CreateSenderArgs(SenderStreamId))
73 Вызывает Client->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject })
```

<a id="sym-148284"></a>

## UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 76 · function

```
UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0202
```

Лямбда AST · строки 76–80

```
75 Захват лямбды — [this]
77 Вызывает Server.Reset()
78 Вызывает ObjectReplicator.Reset()
79 Вызывает WorkspaceMock.Reset()
```

<a id="sym-148285"></a>

## UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 83 · function

```
UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0302
```

Лямбда AST · строки 83–86

```
82 Захват лямбды — [this]
84 Вызывает Client->LeaveReplication()
85 Вызывает ValidateLeaveActivity()
```

<a id="sym-148286"></a>

## UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 88 · function

```
UE::ConcertSyncTests::Replication::FLeaveReplicationActivitySpec::Define::__anon364bea9a0402
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [this]
89 Вызывает Client->GetClientSessionMock()->Disconnect()
90 Вызывает ValidateLeaveActivity()
```

<a id="sym-148287"></a>

## UE::ConcertSyncTests::Replication::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 104 · prototype

```
UE::ConcertSyncTests::Replication::END_DEFINE_SPEC(FMuteReplicationActivitySpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148288"></a>

## UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 107 · function

```
void UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define()
```

AST · строки 107–150

```
109 Вызывает BeforeEach([this] { WorkspaceMock = MakeShared<FReplicationWorkspaceCallInterceptorMock>(); ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef()); Client = &Server->ConnectClient(); Client->JoinReplication(ObjectReplicator->CreateSenderArgs(SenderStreamId)); Client->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }); })
119 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); WorkspaceMock.Reset(); })
126 Вызывает It("When muting replication, an activity is produced", [this] { bool bMuteSuccess = false; Client->GetClientReplicationManager() .MuteObjects({ ObjectReplicator->TestObject }) .Next([&bMuteSuccess](FConcertReplication_ChangeMuteState_Response&& Response) { bMuteSuccess = Response.IsSuccess(); }); TestTrue(TEXT("Mute success"), bMuteSuccess); if (!WorkspaceMock->LastCall_ProduceClientMuteReplicationActivity) { AddError(TEXT("No activity produced")); return; } const auto[EndpointId, EventData] = *WorkspaceMock->LastCall_ProduceClientMuteReplicationActivity; const FConcertReplication_ChangeMuteState_Request& Request = EventData.Request; TestEqual(TEXT("EndpointId"), EndpointId, Client->GetEndpointId()); TestEqual(TEXT("ObjectsToMute.Num()"), Request.ObjectsToMute.Num(), 1); TestEqual(TEXT("ObjectsToUnmute.Num()"), Request.ObjectsToUnmute.Num(), 0); TestTrue(TEXT("ObjectsToMute.Contains(TestObject)"), Request.ObjectsToMute.Contains(ObjectReplicator->TestObject)); })
```

<a id="sym-148289"></a>

## UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 110 · function

```
UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0502
```

Лямбда AST · строки 110–118

```
109 Захват лямбды — [this]
111 Записывает в WorkspaceMock значение MakeShared<FReplicationWorkspaceCallInterceptorMock>()
112 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
113 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef())
114 Записывает в Client значение &Server->ConnectClient()
116 Вызывает Client->JoinReplication(ObjectReplicator->CreateSenderArgs(SenderStreamId))
117 Вызывает Client->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject })
```

<a id="sym-148290"></a>

## UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 120 · function

```
UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0602
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — [this]
121 Вызывает Server.Reset()
122 Вызывает ObjectReplicator.Reset()
123 Вызывает WorkspaceMock.Reset()
```

<a id="sym-148291"></a>

## UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 127 · function

```
UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0702
```

Лямбда AST · строки 127–149

```
126 Захват лямбды — [this]
128 Объявляет — bool bMuteSuccess = false;
129 Вызывает Client->GetClientReplicationManager() .MuteObjects({ ObjectReplicator->TestObject }) .Next([&bMuteSuccess](FConcertReplication_ChangeMuteState_Response&& Response) { bMuteSuccess = Response.IsSuccess(); })
136 Вызывает TestTrue(TEXT("Mute success"), bMuteSuccess)
137 Если (!WorkspaceMock->LastCall_ProduceClientMuteReplicationActivity)
139   Вызывает AddError(TEXT("No activity produced"))
140   Завершает вызов без значения
143 Объявляет — const auto[EndpointId, EventData] = *WorkspaceMock->LastCall_ProduceClientMuteReplicationActivity;
144 Объявляет — const FConcertReplication_ChangeMuteState_Request& Request = EventData.Request;
145 Вызывает TestEqual(TEXT("EndpointId"), EndpointId, Client->GetEndpointId())
146 Вызывает TestEqual(TEXT("ObjectsToMute.Num()"), Request.ObjectsToMute.Num(), 1)
147 Вызывает TestEqual(TEXT("ObjectsToUnmute.Num()"), Request.ObjectsToUnmute.Num(), 0)
148 Вызывает TestTrue(TEXT("ObjectsToMute.Contains(TestObject)"), Request.ObjectsToMute.Contains(ObjectReplicator->TestObject))
```

<a id="sym-148292"></a>

## UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0702::__anon364bea9a0802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 132 · function

```
UE::ConcertSyncTests::Replication::FMuteReplicationActivitySpec::Define::__anon364bea9a0702::__anon364bea9a0802(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [&bMuteSuccess]
133 Записывает в bMuteSuccess значение Response.IsSuccess()
```

<a id="sym-148293"></a>

## UE::ConcertSyncTests::Replication::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 159 · prototype

```
UE::ConcertSyncTests::Replication::END_DEFINE_SPEC(FNoReplicationActivitiesSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148294"></a>

## UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 162 · function

```
void UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define()
```

AST · строки 162–198

```
164 Вызывает BeforeEach([this] { WorkspaceMock = MakeShared<FReplicationWorkspaceCallInterceptorMock>(); ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldEnableReplicationActivities, WorkspaceMock.ToSharedRef()); Client = &Server->ConnectClient(); Client->JoinReplication(ObjectReplicator->CreateSenderArgs()); })
173 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); WorkspaceMock.Reset(); })
180 Вызывает It("When leaving replication, no activity is produced", [this] { Client->LeaveReplication(); TestFalse(TEXT("Activity produced"), WorkspaceMock->LastCall_ProduceClientLeaveReplicationActivity.IsSet()); })
185 Вызывает It("When muting, no activity is produced", [this] { bool bMuteSuccess = false; Client->GetClientReplicationManager() .MuteObjects({ ObjectReplicator->TestObject }) .Next([&bMuteSuccess](FConcertReplication_ChangeMuteState_Response&& Response) { bMuteSuccess = Response.IsSuccess(); }); TestTrue(TEXT("Mute success"), bMuteSuccess); TestFalse(TEXT("Activity produced"), WorkspaceMock->LastCall_ProduceClientMuteReplicationActivity.IsSet()); })
```

<a id="sym-148295"></a>

## UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 165 · function

```
UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0902
```

Лямбда AST · строки 165–172

```
164 Захват лямбды — [this]
166 Записывает в WorkspaceMock значение MakeShared<FReplicationWorkspaceCallInterceptorMock>()
167 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
168 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldEnableReplicationActivities, WorkspaceMock.ToSharedRef())
169 Записывает в Client значение &Server->ConnectClient()
171 Вызывает Client->JoinReplication(ObjectReplicator->CreateSenderArgs())
```

<a id="sym-148296"></a>

## UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 174 · function

```
UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0a02
```

Лямбда AST · строки 174–178

```
173 Захват лямбды — [this]
175 Вызывает Server.Reset()
176 Вызывает ObjectReplicator.Reset()
177 Вызывает WorkspaceMock.Reset()
```

<a id="sym-148297"></a>

## UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 181 · function

```
UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0b02
```

Лямбда AST · строки 181–184

```
180 Захват лямбды — [this]
182 Вызывает Client->LeaveReplication()
183 Вызывает TestFalse(TEXT("Activity produced"), WorkspaceMock->LastCall_ProduceClientLeaveReplicationActivity.IsSet())
```

<a id="sym-148298"></a>

## UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 186 · function

```
UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0c02
```

Лямбда AST · строки 186–197

```
185 Захват лямбды — [this]
187 Объявляет — bool bMuteSuccess = false;
188 Вызывает Client->GetClientReplicationManager() .MuteObjects({ ObjectReplicator->TestObject }) .Next([&bMuteSuccess](FConcertReplication_ChangeMuteState_Response&& Response) { bMuteSuccess = Response.IsSuccess(); })
195 Вызывает TestTrue(TEXT("Mute success"), bMuteSuccess)
196 Вызывает TestFalse(TEXT("Activity produced"), WorkspaceMock->LastCall_ProduceClientMuteReplicationActivity.IsSet())
```

<a id="sym-148299"></a>

## UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0c02::__anon364bea9a0d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/ActivityProduction.spec.cpp, строка 191 · function

```
UE::ConcertSyncTests::Replication::FNoReplicationActivitiesSpec::Define::__anon364bea9a0c02::__anon364bea9a0d02(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [&bMuteSuccess]
192 Записывает в bMuteSuccess значение Response.IsSuccess()
```

<a id="sym-148300"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentDisabled.spec.cpp, строка 18 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FRestoreContentDisabledSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148301"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentDisabled.spec.cpp, строка 21 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define()
```

AST · строки 21–49

```
23 Вызывает BeforeEach([this] { WorkspaceMock = MakeShared<FReplicationWorkspaceCallInterceptorMock>(); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldEnableReplicationActivities, WorkspaceMock.ToSharedRef()); Client = &Server->ConnectClient(); Client->JoinReplicationAsListener({}); })
31 Вызывает AfterEach([this] { Server.Reset(); WorkspaceMock.Reset(); })
37 Вызывает It("If EConcertSyncSessionFlags::ShouldEnableReplicationActivities, then FConcertReplication_RestoreContent_Request fails.", [this] { bool bReceivedResponse = false; Client->GetClientReplicationManager() .RestoreContent() .Next([this, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Error code"), Response.ErrorCode, EConcertReplicationRestoreErrorCode::NotSupported); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
```

<a id="sym-148302"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentDisabled.spec.cpp, строка 24 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0102
```

Лямбда AST · строки 24–30

```
23 Захват лямбды — [this]
25 Записывает в WorkspaceMock значение MakeShared<FReplicationWorkspaceCallInterceptorMock>()
26 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession & ~EConcertSyncSessionFlags::ShouldEnableReplicationActivities, WorkspaceMock.ToSharedRef())
27 Записывает в Client значение &Server->ConnectClient()
29 Вызывает Client->JoinReplicationAsListener({})
```

<a id="sym-148303"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentDisabled.spec.cpp, строка 32 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0202
```

Лямбда AST · строки 32–35

```
31 Захват лямбды — [this]
33 Вызывает Server.Reset()
34 Вызывает WorkspaceMock.Reset()
```

<a id="sym-148304"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentDisabled.spec.cpp, строка 38 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0302
```

Лямбда AST · строки 38–48

```
37 Захват лямбды — [this]
39 Объявляет — bool bReceivedResponse = false;
40 Вызывает Client->GetClientReplicationManager() .RestoreContent() .Next([this, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Error code"), Response.ErrorCode, EConcertReplicationRestoreErrorCode::NotSupported); })
47 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148305"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0302::__anon29b8fbdd0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentDisabled.spec.cpp, строка 43 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentDisabledSpec::Define::__anon29b8fbdd0302::__anon29b8fbdd0402(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [this, &bReceivedResponse]
44 Записывает в bReceivedResponse значение true
45 Вызывает TestEqual(TEXT("Error code"), Response.ErrorCode, EConcertReplicationRestoreErrorCode::NotSupported)
```

<a id="sym-148306"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreAndTestStreamContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 26 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::RestoreAndTestStreamContent(const ConcertSyncClient::Replication::FJoinReplicatedSessionArgs & JoinArgs,TFunctionRef<void (const TArray<FConcertBaseStreamInfo> & Streams)> TestStreamContent,TFunctionRef<void (const TArray<FConcertAuthorityClientInfo> & Authority)> TestAuthorityContent)
```

AST · строки 26–50

```
32 Вызывает Client->JoinReplication(JoinArgs)
34 Вызывает InsertActivityData()
35 Вызывает Client->GetClientReplicationManager().RestoreContent({ .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::RestoreOnTop })
36 Вызывает Client->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this, &TestStreamContent, &TestAuthorityContent](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId()); if (!ClientInfo) { AddError(TEXT("Not restored correctly")); return; } TestStreamContent(ClientInfo->Streams); TestAuthorityContent(ClientInfo->Authority); })
```

<a id="sym-148307"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreAndTestStreamContent::__anon812197f70102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 39 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::RestoreAndTestStreamContent::__anon812197f70102(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 39–49

```
38 Захват лямбды — [this, &TestStreamContent, &TestAuthorityContent]
40 Объявляет — const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId());
41 Если (!ClientInfo)
43   Вызывает AddError(TEXT("Not restored correctly"))
44   Завершает вызов без значения
47 Вызывает TestStreamContent(ClientInfo->Streams)
48 Вызывает TestAuthorityContent(ClientInfo->Authority)
```

<a id="sym-148308"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::InsertActivityData

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 52 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::InsertActivityData() const
```

AST · строки 52–56

```
54 Записывает в WorkspaceMock->ReturnResult_GetLastReplicationActivityByClient значение {{ EConcertSyncReplicationActivityType::LeaveReplication, FConcertSyncReplicationActivity(LeaveReplicationData) }}
55 Записывает в WorkspaceMock->ReturnResult_GetReplicationEventById значение FConcertSyncReplicationEvent(LeaveReplicationData)
```

<a id="sym-148309"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::GetRestoredObjectData

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 57 · function

```
FConcertReplicatedObjectInfo & UE::ConcertSyncTests::Replication::RestoreContent::GetRestoredObjectData()
```

Границы Ctags · строки 57–60

```
59 Возвращает LeaveReplicationData.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[RestoredObject1->TestObject]
```

<a id="sym-148310"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 61 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FRestoreContentPreexistingSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148311"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 64 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define()
```

AST · строки 64–212

```
66 Вызывает BeforeEach([this] { WorkspaceMock = MakeShared<FReplicationWorkspaceCallInterceptorMock>(); PreexistingObject1 = MakeUnique<FObjectTestReplicator>(TEXT("PreexistingObject1")); RestoredObject1 = MakeUnique<FObjectTestReplicator>(TEXT("RestoredObject1")); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef()); Client = &Server->ConnectClient(); LeaveReplicationData.Streams.Add(RestoredObject1->CreateStream(StreamId)); LeaveReplicationData.OwnedObjects.Add({ StreamId, RestoredObject1->TestObject }); })
77 Вызывает AfterEach([this] { WorkspaceMock.Reset(); Server.Reset(); PreexistingObject1.Reset(); RestoredObject1.Reset(); Client = nullptr; LeaveReplicationData = {}; })
87 Вызывает It("Aggregate objects into same stream", [this] { const ConcertSyncClient::Replication::FJoinReplicatedSessionArgs JoinArgs = PreexistingObject1->CreateSenderArgs(StreamId); const auto ValidateStream = [this, &JoinArgs](const TArray<FConcertBaseStreamInfo>& Streams) { if (Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } const FConcertBaseStreamInfo& Stream =Streams[0]; const FConcertReplicatedObjectInfo& ExpectedRestoredContent = GetRestoredObjectData(); const FConcertReplicatedObjectInfo& ExpectedPreexistingContent = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[PreexistingObject1->TestObject]; const FConcertReplicatedObjectInfo* ActualRestoredContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject); const FConcertReplicatedObjectInfo* ActualPreexistingContent = Stream.ReplicationMap.ReplicatedObjects.Find(PreexistingObject1->TestObject); TestTrue(TEXT("Preexisting"), ActualPreexistingContent && *ActualPreexistingContent == ExpectedPreexistingContent); TestTrue(TEXT("Restored"), ActualRestoredContent && *ActualRestoredContent == ExpectedRestoredContent); }; const auto ValidateAuthority = [this](const TArray<FConcertAuthorityClientInfo>& Authority) { if (Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId); TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); }; RestoreAndTestStreamContent(JoinArgs, ValidateStream, ValidateAuthority); })
121 Вызывает It("When restoring on top of object that already has all properties, the properties are retained", [this] { const ConcertSyncClient::Replication::FJoinReplicatedSessionArgs JoinArgs = RestoredObject1->CreateSenderArgs(StreamId); FConcertReplicatedObjectInfo& RestoredData = GetRestoredObjectData(); RestoredData.PropertySelection.ReplicatedProperties = { *FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Float") }) }; const auto ValidateStream = [this, &JoinArgs](const TArray<FConcertBaseStreamInfo>& Streams) { if (Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } const FConcertBaseStreamInfo& Stream = Streams[0]; const FConcertReplicatedObjectInfo* ActualContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject); const FConcertReplicatedObjectInfo& ExpectedContent = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[RestoredObject1->TestObject]; TestTrue(TEXT("Preexisting"), ActualContent && *ActualContent == ExpectedContent); }; const auto ValidateAuthority = [this](const TArray<FConcertAuthorityClientInfo>& Authority) { if (Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId); TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); }; RestoreAndTestStreamContent(JoinArgs, ValidateStream, ValidateAuthority); })
155 Вызывает It("When restoring on top of an object, the properties are properly aggregated", [this] { const TOptional<FConcertPropertyChain> VectorProperty = FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Vector") }); const TOptional<FConcertPropertyChain> VectorXProperty = FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Vector"), TEXT("X") }); const TOptional<FConcertPropertyChain> FloatProperty = FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Float") }); if (!VectorProperty || !VectorXProperty || !FloatProperty) { AddError(TEXT("Error in FConcertPropertyChain::CreateFromPath")); return; } // RestoredObject will already have "Vector.X" to begin with ... ConcertSyncClient::Replication::FJoinReplicatedSessionArgs JoinArgs = RestoredObject1->CreateSenderArgs(StreamId); FConcertReplicatedObjectInfo& JoinData = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[RestoredObject1->TestObject]; JoinData.PropertySelection.ReplicatedProperties = { *VectorProperty, *VectorXProperty }; // ... the data to restore is "Float" ... FConcertReplicatedObjectInfo& RestoredContent = GetRestoredObjectData(); RestoredContent.PropertySelection.ReplicatedProperties = { *FloatProperty }; const auto ValidateStream = [this, &RestoredContent, &VectorProperty, &VectorXProperty, &FloatProperty](const TArray<FConcertBaseStreamInfo>& Streams) { if (Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } const FConcertBaseStreamInfo& Stream = Streams[0]; const FConcertReplicatedObjectInfo* ActualContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject); if (!ActualContent) { AddError(TEXT("No object data")); return; } // ... so the object should now have all 3 properties const TSet<FConcertPropertyChain>& Properties = ActualContent->PropertySelection.ReplicatedProperties; TestEqual(TEXT("Properties.Num() == 3"), Properties.Num(), 3); TestTrue(TEXT("Has property: Vector"), Properties.Contains(*VectorProperty)); TestTrue(TEXT("Has property: Vector.X"), Properties.Contains(*VectorXProperty)); TestTrue(TEXT("Has property: Float"), Properties.Contains(*FloatProperty)); }; const auto ValidateAuthority = [this](const TArray<FConcertAuthorityClientInfo>& Authority) { if (Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId); TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); }; RestoreAndTestStreamContent(JoinArgs, ValidateStream, ValidateAuthority); })
```

<a id="sym-148312"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 67 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70202
```

Лямбда AST · строки 67–76

```
66 Захват лямбды — [this]
68 Записывает в WorkspaceMock значение MakeShared<FReplicationWorkspaceCallInterceptorMock>()
69 Записывает в PreexistingObject1 значение MakeUnique<FObjectTestReplicator>(TEXT("PreexistingObject1"))
70 Записывает в RestoredObject1 значение MakeUnique<FObjectTestReplicator>(TEXT("RestoredObject1"))
71 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef())
72 Записывает в Client значение &Server->ConnectClient()
74 Вызывает LeaveReplicationData.Streams.Add(RestoredObject1->CreateStream(StreamId))
75 Вызывает LeaveReplicationData.OwnedObjects.Add({ StreamId, RestoredObject1->TestObject })
```

<a id="sym-148313"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 78 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70302
```

Лямбда AST · строки 78–85

```
77 Захват лямбды — [this]
79 Вызывает WorkspaceMock.Reset()
80 Вызывает Server.Reset()
81 Вызывает PreexistingObject1.Reset()
82 Вызывает RestoredObject1.Reset()
83 Записывает в Client значение nullptr
84 Записывает в LeaveReplicationData значение {}
```

<a id="sym-148314"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 88 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70402
```

Лямбда AST · строки 88–119

```
87 Захват лямбды — [this]
89 Объявляет — const ConcertSyncClient::Replication::FJoinReplicatedSessionArgs JoinArgs = PreexistingObject1->CreateSenderArgs(StreamId);
90 Объявляет — const auto ValidateStream = [this, &JoinArgs](const TArray<FConcertBaseStreamInfo>& Streams) { if (Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } const FConcertBaseStreamInfo& Stream =Streams[0]; const FConcertReplicatedObjectInfo& ExpectedRestoredContent = GetRestoredObjectData(); const FConcertReplicatedObjectInfo& ExpectedPreexistingContent = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[PreexistingObject1->TestObject]; const FConcertReplicatedObjectInfo* ActualRestoredContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject); const FConcertReplicatedObjectInfo* ActualPreexistingContent = Stream.ReplicationMap.ReplicatedObjects.Find(PreexistingObject1->TestObject); TestTrue(TEXT("Preexisting"), ActualPreexistingContent && *ActualPreexistingContent == ExpectedPreexistingContent); TestTrue(TEXT("Restored"), ActualRestoredContent && *ActualRestoredContent == ExpectedRestoredContent); };
106 Объявляет — const auto ValidateAuthority = [this](const TArray<FConcertAuthorityClientInfo>& Authority) { if (Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId); TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); };
118 Вызывает RestoreAndTestStreamContent(JoinArgs, ValidateStream, ValidateAuthority)
```

<a id="sym-148315"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70402::__anon812197f70502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 91 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70402::__anon812197f70502(const TArray<FConcertBaseStreamInfo>& Streams)
```

Лямбда AST · строки 91–105

```
90 Захват лямбды — [this, &JoinArgs]
92 Если (Streams.Num() != 1)
94   Вызывает AddError(TEXT("Wrong streams"))
95   Завершает вызов без значения
98 Объявляет — const FConcertBaseStreamInfo& Stream =Streams[0];
99 Объявляет — const FConcertReplicatedObjectInfo& ExpectedRestoredContent = GetRestoredObjectData();
100 Объявляет — const FConcertReplicatedObjectInfo& ExpectedPreexistingContent = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[PreexistingObject1->TestObject];
101 Объявляет — const FConcertReplicatedObjectInfo* ActualRestoredContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject);
102 Объявляет — const FConcertReplicatedObjectInfo* ActualPreexistingContent = Stream.ReplicationMap.ReplicatedObjects.Find(PreexistingObject1->TestObject);
103 Вызывает TestTrue(TEXT("Preexisting"), ActualPreexistingContent && *ActualPreexistingContent == ExpectedPreexistingContent)
104 Вызывает TestTrue(TEXT("Restored"), ActualRestoredContent && *ActualRestoredContent == ExpectedRestoredContent)
```

<a id="sym-148316"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70402::__anon812197f70602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 107 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70402::__anon812197f70602(const TArray<FConcertAuthorityClientInfo>& Authority)
```

Лямбда AST · строки 107–117

```
106 Захват лямбды — [this]
108 Если (Authority.Num() != 1)
110   Вызывает AddError(TEXT("Wrong authority"))
111   Завершает вызов без значения
114 Вызывает TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId)
115 Вызывает TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1)
116 Вызывает TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject))
```

<a id="sym-148317"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 122 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70702
```

Лямбда AST · строки 122–153

```
121 Захват лямбды — [this]
123 Объявляет — const ConcertSyncClient::Replication::FJoinReplicatedSessionArgs JoinArgs = RestoredObject1->CreateSenderArgs(StreamId);
124 Объявляет — FConcertReplicatedObjectInfo& RestoredData = GetRestoredObjectData();
125 Записывает в RestoredData.PropertySelection.ReplicatedProperties значение { *FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Float") }) }
127 Объявляет — const auto ValidateStream = [this, &JoinArgs](const TArray<FConcertBaseStreamInfo>& Streams) { if (Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } const FConcertBaseStreamInfo& Stream = Streams[0]; const FConcertReplicatedObjectInfo* ActualContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject); const FConcertReplicatedObjectInfo& ExpectedContent = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[RestoredObject1->TestObject]; TestTrue(TEXT("Preexisting"), ActualContent && *ActualContent == ExpectedContent); };
140 Объявляет — const auto ValidateAuthority = [this](const TArray<FConcertAuthorityClientInfo>& Authority) { if (Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId); TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); };
152 Вызывает RestoreAndTestStreamContent(JoinArgs, ValidateStream, ValidateAuthority)
```

<a id="sym-148318"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70702::__anon812197f70802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 128 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70702::__anon812197f70802(const TArray<FConcertBaseStreamInfo>& Streams)
```

Лямбда AST · строки 128–139

```
127 Захват лямбды — [this, &JoinArgs]
129 Если (Streams.Num() != 1)
131   Вызывает AddError(TEXT("Wrong streams"))
132   Завершает вызов без значения
135 Объявляет — const FConcertBaseStreamInfo& Stream = Streams[0];
136 Объявляет — const FConcertReplicatedObjectInfo* ActualContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject);
137 Объявляет — const FConcertReplicatedObjectInfo& ExpectedContent = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[RestoredObject1->TestObject];
138 Вызывает TestTrue(TEXT("Preexisting"), ActualContent && *ActualContent == ExpectedContent)
```

<a id="sym-148319"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70702::__anon812197f70902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 141 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70702::__anon812197f70902(const TArray<FConcertAuthorityClientInfo>& Authority)
```

Лямбда AST · строки 141–151

```
140 Захват лямбды — [this]
142 Если (Authority.Num() != 1)
144   Вызывает AddError(TEXT("Wrong authority"))
145   Завершает вызов без значения
148 Вызывает TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId)
149 Вызывает TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1)
150 Вызывает TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject))
```

<a id="sym-148320"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 156 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70a02
```

Лямбда AST · строки 156–211

```
155 Захват лямбды — [this]
157 Объявляет — const TOptional<FConcertPropertyChain> VectorProperty = FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Vector") });
158 Объявляет — const TOptional<FConcertPropertyChain> VectorXProperty = FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Vector"), TEXT("X") });
159 Объявляет — const TOptional<FConcertPropertyChain> FloatProperty = FConcertPropertyChain::CreateFromPath(*RestoredObject1->TestObject->GetClass(), { TEXT("Float") });
160 Если (!VectorProperty || !VectorXProperty || !FloatProperty)
162   Вызывает AddError(TEXT("Error in FConcertPropertyChain::CreateFromPath"))
163   Завершает вызов без значения
167 Объявляет — ConcertSyncClient::Replication::FJoinReplicatedSessionArgs JoinArgs = RestoredObject1->CreateSenderArgs(StreamId);
168 Объявляет — FConcertReplicatedObjectInfo& JoinData = JoinArgs.Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects[RestoredObject1->TestObject];
169 Записывает в JoinData.PropertySelection.ReplicatedProperties значение { *VectorProperty, *VectorXProperty }
172 Объявляет — FConcertReplicatedObjectInfo& RestoredContent = GetRestoredObjectData();
173 Записывает в RestoredContent.PropertySelection.ReplicatedProperties значение { *FloatProperty }
175 Объявляет — const auto ValidateStream = [this, &RestoredContent, &VectorProperty, &VectorXProperty, &FloatProperty](const TArray<FConcertBaseStreamInfo>& Streams) { if (Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } const FConcertBaseStreamInfo& Stream = Streams[0]; const FConcertReplicatedObjectInfo* ActualContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject); if (!ActualContent) { AddError(TEXT("No object data")); return; } // ... so the object should now have all 3 properties const TSet<FConcertPropertyChain>& Properties = ActualContent->PropertySelection.ReplicatedProperties; TestEqual(TEXT("Properties.Num() == 3"), Properties.Num(), 3); TestTrue(TEXT("Has property: Vector"), Properties.Contains(*VectorProperty)); TestTrue(TEXT("Has property: Vector.X"), Properties.Contains(*VectorXProperty)); TestTrue(TEXT("Has property: Float"), Properties.Contains(*FloatProperty)); };
198 Объявляет — const auto ValidateAuthority = [this](const TArray<FConcertAuthorityClientInfo>& Authority) { if (Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId); TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); };
210 Вызывает RestoreAndTestStreamContent(JoinArgs, ValidateStream, ValidateAuthority)
```

<a id="sym-148321"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70a02::__anon812197f70b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 176 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70a02::__anon812197f70b02(const TArray<FConcertBaseStreamInfo>& Streams)
```

Лямбда AST · строки 176–197

```
175 Захват лямбды — [this, &RestoredContent, &VectorProperty, &VectorXProperty, &FloatProperty]
177 Если (Streams.Num() != 1)
179   Вызывает AddError(TEXT("Wrong streams"))
180   Завершает вызов без значения
183 Объявляет — const FConcertBaseStreamInfo& Stream = Streams[0];
184 Объявляет — const FConcertReplicatedObjectInfo* ActualContent = Stream.ReplicationMap.ReplicatedObjects.Find(RestoredObject1->TestObject);
185 Если (!ActualContent)
187   Вызывает AddError(TEXT("No object data"))
188   Завершает вызов без значения
192 Объявляет — const TSet<FConcertPropertyChain>& Properties = ActualContent->PropertySelection.ReplicatedProperties;
193 Вызывает TestEqual(TEXT("Properties.Num() == 3"), Properties.Num(), 3)
194 Вызывает TestTrue(TEXT("Has property: Vector"), Properties.Contains(*VectorProperty))
195 Вызывает TestTrue(TEXT("Has property: Vector.X"), Properties.Contains(*VectorXProperty))
196 Вызывает TestTrue(TEXT("Has property: Float"), Properties.Contains(*FloatProperty))
```

<a id="sym-148322"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70a02::__anon812197f70c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentPreexisting.spec.cpp, строка 199 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPreexistingSpec::Define::__anon812197f70a02::__anon812197f70c02(const TArray<FConcertAuthorityClientInfo>& Authority)
```

Лямбда AST · строки 199–209

```
198 Захват лямбды — [this]
200 Если (Authority.Num() != 1)
202   Вызывает AddError(TEXT("Wrong authority"))
203   Завершает вызов без значения
206 Вызывает TestEqual(TEXT("StreamId"), Authority[0].StreamId, StreamId)
207 Вызывает TestEqual(TEXT("1 owned object"), Authority[0].AuthoredObjects.Num(), 1)
208 Вызывает TestTrue(TEXT("Restored object is owned"), Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject))
```

<a id="sym-148323"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::InsertActivityData

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 34 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::InsertActivityData() const
```

AST · строки 34–38

```
36 Записывает в WorkspaceMock->ReturnResult_GetLastReplicationActivityByClient значение {{ EConcertSyncReplicationActivityType::LeaveReplication, FConcertSyncReplicationActivity(LeaveReplicationData) }}
37 Записывает в WorkspaceMock->ReturnResult_GetReplicationEventById значение FConcertSyncReplicationEvent(LeaveReplicationData)
```

<a id="sym-148324"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreThenTestErrorCode

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 40 · function

```
TFuture<FConcertReplication_RestoreContent_Response> UE::ConcertSyncTests::Replication::RestoreContent::RestoreThenTestErrorCode(const FConcertReplication_RestoreContent_Request & Request,EConcertReplicationRestoreErrorCode ExpectedErrorCode)
```

AST · строки 40–53

```
42 Объявляет — bool bReceivedResponse = false;
43 Объявляет — TFuture<FConcertReplication_RestoreContent_Response> Future = Client->GetClientReplicationManager() .RestoreContent(Request) .Next([this, ExpectedErrorCode, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("Error code"), Response.ErrorCode, ExpectedErrorCode); return Response; });
51 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
52 Возвращает MoveTemp(Future)
```

<a id="sym-148325"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreThenTestErrorCode::__anon40d953300102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 46 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::RestoreThenTestErrorCode::__anon40d953300102(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 46–50

```
45 Захват лямбды — [this, ExpectedErrorCode, &bReceivedResponse]
47 Записывает в bReceivedResponse значение true
48 Вызывает TestEqual(TEXT("Error code"), Response.ErrorCode, ExpectedErrorCode)
49 Возвращает Response
```

<a id="sym-148326"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreStreamAndAuthorityThenTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 55 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::RestoreStreamAndAuthorityThenTest(const FConcertReplication_RestoreContent_Request & Request,ERestoreTestFlags Flags=ERestoreTestFlags::TestForAuthority)
```

AST · строки 55–130

```
58 Объявляет — FReplicationClient& Receiver = Server->ConnectClient();
59 Вызывает Receiver.JoinReplicationAsListener({ RestoredObject1->TestObject, RestoredObject2->TestObject })
62 Вызывает InsertActivityData()
63 Вызывает RestoreThenTestErrorCode( Request, EConcertReplicationRestoreErrorCode::Success ) .Next([this, Flags](FConcertReplication_RestoreContent_Response&& Response) { if (EnumHasAnyFlags(Flags, ERestoreTestFlags::TestForAuthority)) { TestEqual(TEXT("NewControlStates.Num() == 2"), Response.SyncControl.NewControlStates.Num(), 2); const bool* bNewSyncControl1 = Response.SyncControl.NewControlStates.Find({ RestoreStreamId, RestoredObject1->TestObject }); const bool* bNewSyncControl2 = Response.SyncControl.NewControlStates.Find({ RestoreStreamId, RestoredObject2->TestObject }); TestTrue(TEXT("Sync Control 1"), bNewSyncControl1 && *bNewSyncControl1); TestTrue(TEXT("Sync Control 2"), bNewSyncControl2 && *bNewSyncControl2); } })
82 Если (EnumHasAnyFlags(Flags, ERestoreTestFlags::TestForAuthority))
84   Вызывает Client->GetBridgeMock().InjectAvailableObject(*RestoredObject1->TestObject)
85   Вызывает RestoredObject1->SimulateSendObjectToReceiver(*this, { *Client, *Server, Receiver }, { RestoreStreamId })
86   Вызывает RestoredObject1->TestValuesWereReplicated(*this)
89   Вызывает Client->GetBridgeMock().HideObject(*RestoredObject1->TestObject)
90   Вызывает Client->GetBridgeMock().InjectAvailableObject(*RestoredObject2->TestObject)
91   Вызывает RestoredObject2->SimulateSendObjectToReceiver(*this, { *Client, *Server, Receiver }, { RestoreStreamId })
92   Вызывает RestoredObject2->TestValuesWereReplicated(*this)
98 Вызывает Client->GetClientReplicationManager() .QueryClientInfo({ { Client->GetEndpointId() } }) .Next([this, Flags](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()]; if (ClientInfo.Streams.Num() != 1) { AddError(TEXT("Stream not found")); return; } const FConcertBaseStreamInfo& Stream = ClientInfo.Streams[0]; // This catches everything... TestTrue(TEXT("Stream content"), Stream == LeaveReplicationData.Streams[0].BaseDescription); // ... but for easier debugging we'll test some specific things now TestEqual(TEXT("StreamId"), Stream.Identifier, RestoreStreamId); TestEqual(TEXT("Frequency"), Stream.FrequencySettings, LeaveReplicationData.Streams[0].BaseDescription.FrequencySettings); if (!EnumHasAnyFlags(Flags, ERestoreTestFlags::TestForAuthority)) { return; } if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Expected client authority")); return; } TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestEqual(TEXT("Owns 2 objects"), ClientInfo.Authority[0].AuthoredObjects.Num(), 2); TestTrue(TEXT("Owns correct RestoredObject1"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject1->TestObject })); TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject })); })
```

<a id="sym-148327"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreStreamAndAuthorityThenTest::__anon40d953300202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 68 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::RestoreStreamAndAuthorityThenTest::__anon40d953300202(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 68–77

```
67 Захват лямбды — [this, Flags]
69 Если (EnumHasAnyFlags(Flags, ERestoreTestFlags::TestForAuthority))
71   Вызывает TestEqual(TEXT("NewControlStates.Num() == 2"), Response.SyncControl.NewControlStates.Num(), 2)
72   Объявляет — const bool* bNewSyncControl1 = Response.SyncControl.NewControlStates.Find({ RestoreStreamId, RestoredObject1->TestObject });
73   Объявляет — const bool* bNewSyncControl2 = Response.SyncControl.NewControlStates.Find({ RestoreStreamId, RestoredObject2->TestObject });
74   Вызывает TestTrue(TEXT("Sync Control 1"), bNewSyncControl1 && *bNewSyncControl1)
75   Вызывает TestTrue(TEXT("Sync Control 2"), bNewSyncControl2 && *bNewSyncControl2)
```

<a id="sym-148328"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreStreamAndAuthorityThenTest::__anon40d953300302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 101 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::RestoreStreamAndAuthorityThenTest::__anon40d953300302(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 101–129

```
100 Захват лямбды — [this, Flags]
102 Объявляет — const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()];
103 Если (ClientInfo.Streams.Num() != 1)
105   Вызывает AddError(TEXT("Stream not found"))
106   Завершает вызов без значения
108 Объявляет — const FConcertBaseStreamInfo& Stream = ClientInfo.Streams[0];
110 Вызывает TestTrue(TEXT("Stream content"), Stream == LeaveReplicationData.Streams[0].BaseDescription)
112 Вызывает TestEqual(TEXT("StreamId"), Stream.Identifier, RestoreStreamId)
113 Вызывает TestEqual(TEXT("Frequency"), Stream.FrequencySettings, LeaveReplicationData.Streams[0].BaseDescription.FrequencySettings)
115 Если (!EnumHasAnyFlags(Flags, ERestoreTestFlags::TestForAuthority))
117   Завершает вызов без значения
120 Если (ClientInfo.Authority.Num() != 1)
122   Вызывает AddError(TEXT("Expected client authority"))
123   Завершает вызов без значения
125 Вызывает TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId)
126 Вызывает TestEqual(TEXT("Owns 2 objects"), ClientInfo.Authority[0].AuthoredObjects.Num(), 2)
127 Вызывает TestTrue(TEXT("Owns correct RestoredObject1"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject1->TestObject }))
128 Вызывает TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject }))
```

<a id="sym-148329"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::MakeClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 132 · function

```
FConcertClientInfo UE::ConcertSyncTests::Replication::RestoreContent::MakeClientInfo()
```

AST · строки 132–132

```
132 Возвращает FConcertClientInfo { .DeviceName = TEXT("MainDeviceName"), .DisplayName = TEXT("MainClientName") }
```

<a id="sym-148330"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 133 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FRestoreContentWithNoPreExistingSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148331"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 136 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define()
```

AST · строки 136–393

```
138 Вызывает BeforeEach([this] { WorkspaceMock = MakeShared<FReplicationWorkspaceCallInterceptorMock>(); RestoredObject1 = MakeUnique<FObjectTestReplicator>(TEXT("Object1")); RestoredObject2 = MakeUnique<FObjectTestReplicator>(TEXT("Object2")); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef()); Client = &Server->ConnectClient(MakeClientInfo()); FConcertReplicationStream Stream = RestoredObject1->CreateStream(RestoreStreamId, EConcertObjectReplicationMode::SpecifiedRate, 21); RestoredObject2->AddToStream(Stream, EConcertObjectReplicationMode::SpecifiedRate, 42); LeaveReplicationData.Streams.Add(Stream); LeaveReplicationData.OwnedObjects.Add({ RestoreStreamId, RestoredObject1->TestObject }); LeaveReplicationData.OwnedObjects.Add({ RestoreStreamId, RestoredObject2->TestObject }); Client->JoinReplication(); })
154 Вызывает AfterEach([this] { WorkspaceMock.Reset(); Server.Reset(); RestoredObject1.Reset(); RestoredObject2.Reset(); Client = nullptr; LeaveReplicationData = {}; })
164 Вызывает Describe("Restores content correctly", [this] { // Try all permutations of flags const auto BuildTests = [this](EConcertReplicationAuthorityRestoreMode Mode) { It("StreamsAndAuthority", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); It("StreamsAndAuthority | RestoreOnTop", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::RestoreOnTop; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); It("StreamsAndAuthority | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); It("StreamsAndAuthority | RestoreOnTop | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); Describe("Streams only", [this, Mode] { AfterEach([this] { TestTrue(TEXT("Client thinks it has no authority"), Client->GetClientReplicationManager().GetClientOwnedObjects().IsEmpty()); TestTrue(TEXT("Client thinks it has no sync control"), Client->GetClientReplicationManager().GetSyncControlledObjects().IsEmpty()); Client->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { if (const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId())) { TestTrue(TEXT("No authority on server"), ClientInfo->Authority.IsEmpty()); } else { AddError(TEXT("Streams were not restored")); } }); }); It("None", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::None; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("RestoreOnTop", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("RestoreOnTop | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); }); }; Describe("ExcludeAlreadyOwnedObjectPropertiesFromStream", [this, BuildTests] { BuildTests(EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectPropertiesFromStream); }); Describe("IncludeAlreadyOwnedObjectPropertiesInStream", [this, BuildTests] { BuildTests(EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectPropertiesInStream); }); Describe("AllOrNothing", [this, BuildTests] { BuildTests(EConcertReplicationAuthorityRestoreMode::AllOrNothing); }); })
249 Вызывает Describe("ClientInfo", [this] { It("Is contained when EConcertReplicationRestoreContentFlagsSendNewState is set", [this] { InsertActivityData(); RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::SendNewState }, EConcertReplicationRestoreErrorCode::Success ) .Next([this](FConcertReplication_RestoreContent_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo; if (ClientInfo.Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } TestEqual(TEXT("Stream Content"), ClientInfo.Streams[0], LeaveReplicationData.Streams[0].BaseDescription); if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("Authority StreamId"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestTrue(TEXT("Authority RestoredObject1"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); TestTrue(TEXT("Authority RestoredObject2"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject2->TestObject)); }); }); It("Is not contained when EConcertReplicationRestoreContentFlagsSendNewState is not set", [this] { InsertActivityData(); RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority }, EConcertReplicationRestoreErrorCode::Success ) .Next([this](FConcertReplication_RestoreContent_Response&& Response) { TestTrue(TEXT("No ClientInfo"), Response.ClientInfo.IsEmpty()); }); }); })
293 Вызывает Describe("When another client has authority", [this] { BeforeEach([this] { InsertActivityData(); FReplicationClient& OtherClient = Server->ConnectClient(); OtherClient.JoinReplication(RestoredObject1->CreateSenderArgs()); OtherClient.GetClientReplicationManager().TakeAuthorityOver({ RestoredObject1->TestObject }); }); It("When request has EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectsFromStream, the object is excluded from the stream", [this] { RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectPropertiesFromStream }, EConcertReplicationRestoreErrorCode::Success ); Client->GetClientReplicationManager() .QueryClientInfo({ { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()]; if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Expected client authority")); return; } TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestEqual(TEXT("Owns 1 objects"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject })); TestEqual(TEXT("No streams"), ClientInfo.Streams.Num(), 1); FConcertBaseStreamInfo ExpectedStream = LeaveReplicationData.Streams[0].BaseDescription; ExpectedStream.ReplicationMap.ReplicatedObjects.Remove(RestoredObject1->TestObject); ExpectedStream.FrequencySettings.ObjectOverrides.Remove(RestoredObject1->TestObject); const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; }); TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == ExpectedStream); }); }); It("When request has EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectsInStream, the object is included in the stream", [this] { RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectPropertiesInStream }, EConcertReplicationRestoreErrorCode::Success ); Client->GetClientReplicationManager() .QueryClientInfo({ { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()]; if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Expected client authority")); return; } TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestEqual(TEXT("Owns 1 object"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject })); TestEqual(TEXT("1 stream"), ClientInfo.Streams.Num(), 1); const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; }); TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == LeaveReplicationData.Streams[0].BaseDescription); }); }); It("When request has EConcertReplicationAuthorityRestoreMode::AllOrNothing, the request fails", [this] { RestoreThenTestErrorCode({ .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::AllOrNothing }, EConcertReplicationRestoreErrorCode::AuthorityConflict); RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::None, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::AllOrNothing }, EConcertReplicationRestoreErrorCode::AuthorityConflict ); }); })
369 Вызывает It("When there is the 'same' client and request has ValidateUniqueClient flag, the error code is NameConflict", [this] { InsertActivityData(); Server->ConnectClient(MakeClientInfo()); RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::ValidateUniqueClient }, EConcertReplicationRestoreErrorCode::NameConflict ); })
378 Вызывает It("When ActivityId references unknown activity, the error code is InvalidActivity.", [this] { constexpr int64 InvalidActivityId = 42; RestoreThenTestErrorCode( { .ActivityId = { InvalidActivityId } }, EConcertReplicationRestoreErrorCode::NoSuchActivity ); })
386 Вызывает It("When ActivityId is left unset and there is no activity, the error code is Success.", [this] { RestoreThenTestErrorCode( { }, EConcertReplicationRestoreErrorCode::Success ); })
```

<a id="sym-148332"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 139 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300402
```

Лямбда AST · строки 139–153

```
138 Захват лямбды — [this]
140 Записывает в WorkspaceMock значение MakeShared<FReplicationWorkspaceCallInterceptorMock>()
141 Записывает в RestoredObject1 значение MakeUnique<FObjectTestReplicator>(TEXT("Object1"))
142 Записывает в RestoredObject2 значение MakeUnique<FObjectTestReplicator>(TEXT("Object2"))
143 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, WorkspaceMock.ToSharedRef())
144 Записывает в Client значение &Server->ConnectClient(MakeClientInfo())
146 Объявляет — FConcertReplicationStream Stream = RestoredObject1->CreateStream(RestoreStreamId, EConcertObjectReplicationMode::SpecifiedRate, 21);
147 Вызывает RestoredObject2->AddToStream(Stream, EConcertObjectReplicationMode::SpecifiedRate, 42)
148 Вызывает LeaveReplicationData.Streams.Add(Stream)
149 Вызывает LeaveReplicationData.OwnedObjects.Add({ RestoreStreamId, RestoredObject1->TestObject })
150 Вызывает LeaveReplicationData.OwnedObjects.Add({ RestoreStreamId, RestoredObject2->TestObject })
152 Вызывает Client->JoinReplication()
```

<a id="sym-148333"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 155 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300502
```

Лямбда AST · строки 155–162

```
154 Захват лямбды — [this]
156 Вызывает WorkspaceMock.Reset()
157 Вызывает Server.Reset()
158 Вызывает RestoredObject1.Reset()
159 Вызывает RestoredObject2.Reset()
160 Записывает в Client значение nullptr
161 Записывает в LeaveReplicationData значение {}
```

<a id="sym-148334"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 165 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602
```

Лямбда AST · строки 165–247

```
164 Захват лямбды — [this]
167 Объявляет — const auto BuildTests = [this](EConcertReplicationAuthorityRestoreMode Mode) { It("StreamsAndAuthority", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); It("StreamsAndAuthority | RestoreOnTop", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::RestoreOnTop; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); It("StreamsAndAuthority | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); It("StreamsAndAuthority | RestoreOnTop | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); }); Describe("Streams only", [this, Mode] { AfterEach([this] { TestTrue(TEXT("Client thinks it has no authority"), Client->GetClientReplicationManager().GetClientOwnedObjects().IsEmpty()); TestTrue(TEXT("Client thinks it has no sync control"), Client->GetClientReplicationManager().GetSyncControlledObjects().IsEmpty()); Client->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { if (const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId())) { TestTrue(TEXT("No authority on server"), ClientInfo->Authority.IsEmpty()); } else { AddError(TEXT("Streams were not restored")); } }); }); It("None", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::None; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("RestoreOnTop", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("RestoreOnTop | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); }); };
235 Вызывает Describe("ExcludeAlreadyOwnedObjectPropertiesFromStream", [this, BuildTests] { BuildTests(EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectPropertiesFromStream); })
239 Вызывает Describe("IncludeAlreadyOwnedObjectPropertiesInStream", [this, BuildTests] { BuildTests(EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectPropertiesInStream); })
243 Вызывает Describe("AllOrNothing", [this, BuildTests] { BuildTests(EConcertReplicationAuthorityRestoreMode::AllOrNothing); })
```

<a id="sym-148335"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 168 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702(EConcertReplicationAuthorityRestoreMode Mode)
```

Лямбда AST · строки 168–233

```
167 Захват лямбды — [this]
169 Вызывает It("StreamsAndAuthority", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); })
174 Вызывает It("StreamsAndAuthority | RestoreOnTop", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::RestoreOnTop; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); })
179 Вызывает It("StreamsAndAuthority | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); })
184 Вызывает It("StreamsAndAuthority | RestoreOnTop | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }); })
190 Вызывает Describe("Streams only", [this, Mode] { AfterEach([this] { TestTrue(TEXT("Client thinks it has no authority"), Client->GetClientReplicationManager().GetClientOwnedObjects().IsEmpty()); TestTrue(TEXT("Client thinks it has no sync control"), Client->GetClientReplicationManager().GetSyncControlledObjects().IsEmpty()); Client->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { if (const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId())) { TestTrue(TEXT("No authority on server"), ClientInfo->Authority.IsEmpty()); } else { AddError(TEXT("Streams were not restored")); } }); }); It("None", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::None; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("RestoreOnTop", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); It("RestoreOnTop | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); }); })
```

<a id="sym-148336"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 170 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300802
```

Лямбда AST · строки 170–173

```
169 Захват лямбды — [this, Mode]
171 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority;
172 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode })
```

<a id="sym-148337"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 175 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300902
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [this, Mode]
176 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::RestoreOnTop;
177 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode })
```

<a id="sym-148338"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 180 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300a02
```

Лямбда AST · строки 180–183

```
179 Захват лямбды — [this, Mode]
181 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient;
182 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode })
```

<a id="sym-148339"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 185 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300b02
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [this, Mode]
186 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::ValidateUniqueClient;
187 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode })
```

<a id="sym-148340"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 191 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02
```

Лямбда AST · строки 191–232

```
190 Захват лямбды — [this, Mode]
192 Вызывает AfterEach([this] { TestTrue(TEXT("Client thinks it has no authority"), Client->GetClientReplicationManager().GetClientOwnedObjects().IsEmpty()); TestTrue(TEXT("Client thinks it has no sync control"), Client->GetClientReplicationManager().GetSyncControlledObjects().IsEmpty()); Client->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { if (const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId())) { TestTrue(TEXT("No authority on server"), ClientInfo->Authority.IsEmpty()); } else { AddError(TEXT("Streams were not restored")); } }); })
212 Вызывает It("None", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::None; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); })
217 Вызывает It("RestoreOnTop", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); })
222 Вызывает It("ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); })
227 Вызывает It("RestoreOnTop | ValidateUniqueClient", [this, Mode] { const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop | EConcertReplicationRestoreContentFlags::ValidateUniqueClient; RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None); })
```

<a id="sym-148341"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953300d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 193 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953300d02
```

Лямбда AST · строки 193–210

```
192 Захват лямбды — [this]
194 Вызывает TestTrue(TEXT("Client thinks it has no authority"), Client->GetClientReplicationManager().GetClientOwnedObjects().IsEmpty())
195 Вызывает TestTrue(TEXT("Client thinks it has no sync control"), Client->GetClientReplicationManager().GetSyncControlledObjects().IsEmpty())
197 Вызывает Client->GetClientReplicationManager() .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { if (const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId())) { TestTrue(TEXT("No authority on server"), ClientInfo->Authority.IsEmpty()); } else { AddError(TEXT("Streams were not restored")); } })
```

<a id="sym-148342"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953300d02::__anon40d953300e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 200 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953300d02::__anon40d953300e02(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 200–209

```
199 Захват лямбды — [this]
201 Если (const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId()))
203   Вызывает TestTrue(TEXT("No authority on server"), ClientInfo->Authority.IsEmpty())
205 Иначе
207   Вызывает AddError(TEXT("Streams were not restored"))
```

<a id="sym-148343"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953300f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 213 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953300f02
```

Лямбда AST · строки 213–216

```
212 Захват лямбды — [this, Mode]
214 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::None;
215 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None)
```

<a id="sym-148344"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953301002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 218 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953301002
```

Лямбда AST · строки 218–221

```
217 Захват лямбды — [this, Mode]
219 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop;
220 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None)
```

<a id="sym-148345"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953301102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 223 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953301102
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — [this, Mode]
224 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::ValidateUniqueClient;
225 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None)
```

<a id="sym-148346"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953301202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 228 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953300702::__anon40d953300c02::__anon40d953301202
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [this, Mode]
229 Объявляет — const EConcertReplicationRestoreContentFlags Flags = EConcertReplicationRestoreContentFlags::RestoreOnTop | EConcertReplicationRestoreContentFlags::ValidateUniqueClient;
230 Вызывает RestoreStreamAndAuthorityThenTest({ .Flags = Flags, .AuthorityRestorationMode = Mode }, ERestoreTestFlags::None)
```

<a id="sym-148347"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953301302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 236 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953301302
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [this, BuildTests]
237 Вызывает BuildTests(EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectPropertiesFromStream)
```

<a id="sym-148348"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953301402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 240 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953301402
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this, BuildTests]
241 Вызывает BuildTests(EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectPropertiesInStream)
```

<a id="sym-148349"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953301502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 244 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953300602::__anon40d953301502
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [this, BuildTests]
245 Вызывает BuildTests(EConcertReplicationAuthorityRestoreMode::AllOrNothing)
```

<a id="sym-148350"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 250 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602
```

Лямбда AST · строки 250–291

```
249 Захват лямбды — [this]
251 Вызывает It("Is contained when EConcertReplicationRestoreContentFlagsSendNewState is set", [this] { InsertActivityData(); RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::SendNewState }, EConcertReplicationRestoreErrorCode::Success ) .Next([this](FConcertReplication_RestoreContent_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo; if (ClientInfo.Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } TestEqual(TEXT("Stream Content"), ClientInfo.Streams[0], LeaveReplicationData.Streams[0].BaseDescription); if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("Authority StreamId"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestTrue(TEXT("Authority RestoredObject1"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); TestTrue(TEXT("Authority RestoredObject2"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject2->TestObject)); }); })
279 Вызывает It("Is not contained when EConcertReplicationRestoreContentFlagsSendNewState is not set", [this] { InsertActivityData(); RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority }, EConcertReplicationRestoreErrorCode::Success ) .Next([this](FConcertReplication_RestoreContent_Response&& Response) { TestTrue(TEXT("No ClientInfo"), Response.ClientInfo.IsEmpty()); }); })
```

<a id="sym-148351"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 252 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301702
```

Лямбда AST · строки 252–277

```
251 Захват лямбды — [this]
253 Вызывает InsertActivityData()
254 Вызывает RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority | EConcertReplicationRestoreContentFlags::SendNewState }, EConcertReplicationRestoreErrorCode::Success ) .Next([this](FConcertReplication_RestoreContent_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo; if (ClientInfo.Streams.Num() != 1) { AddError(TEXT("Wrong streams")); return; } TestEqual(TEXT("Stream Content"), ClientInfo.Streams[0], LeaveReplicationData.Streams[0].BaseDescription); if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Wrong authority")); return; } TestEqual(TEXT("Authority StreamId"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestTrue(TEXT("Authority RestoredObject1"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject)); TestTrue(TEXT("Authority RestoredObject2"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject2->TestObject)); })
```

<a id="sym-148352"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301702::__anon40d953301802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 259 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301702::__anon40d953301802(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 259–276

```
258 Захват лямбды — [this]
260 Объявляет — const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo;
261 Если (ClientInfo.Streams.Num() != 1)
263   Вызывает AddError(TEXT("Wrong streams"))
264   Завершает вызов без значения
266 Вызывает TestEqual(TEXT("Stream Content"), ClientInfo.Streams[0], LeaveReplicationData.Streams[0].BaseDescription)
268 Если (ClientInfo.Authority.Num() != 1)
270   Вызывает AddError(TEXT("Wrong authority"))
271   Завершает вызов без значения
273 Вызывает TestEqual(TEXT("Authority StreamId"), ClientInfo.Authority[0].StreamId, RestoreStreamId)
274 Вызывает TestTrue(TEXT("Authority RestoredObject1"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject1->TestObject))
275 Вызывает TestTrue(TEXT("Authority RestoredObject2"), ClientInfo.Authority[0].AuthoredObjects.Contains(RestoredObject2->TestObject))
```

<a id="sym-148353"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 280 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301902
```

Лямбда AST · строки 280–290

```
279 Захват лямбды — [this]
281 Вызывает InsertActivityData()
282 Вызывает RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority }, EConcertReplicationRestoreErrorCode::Success ) .Next([this](FConcertReplication_RestoreContent_Response&& Response) { TestTrue(TEXT("No ClientInfo"), Response.ClientInfo.IsEmpty()); })
```

<a id="sym-148354"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301902::__anon40d953301a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 287 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301602::__anon40d953301902::__anon40d953301a02(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Вызывает TestTrue(TEXT("No ClientInfo"), Response.ClientInfo.IsEmpty())
```

<a id="sym-148355"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 294 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02
```

Лямбда AST · строки 294–367

```
293 Захват лямбды — [this]
295 Вызывает BeforeEach([this] { InsertActivityData(); FReplicationClient& OtherClient = Server->ConnectClient(); OtherClient.JoinReplication(RestoredObject1->CreateSenderArgs()); OtherClient.GetClientReplicationManager().TakeAuthorityOver({ RestoredObject1->TestObject }); })
304 Вызывает It("When request has EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectsFromStream, the object is excluded from the stream", [this] { RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectPropertiesFromStream }, EConcertReplicationRestoreErrorCode::Success ); Client->GetClientReplicationManager() .QueryClientInfo({ { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()]; if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Expected client authority")); return; } TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestEqual(TEXT("Owns 1 objects"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject })); TestEqual(TEXT("No streams"), ClientInfo.Streams.Num(), 1); FConcertBaseStreamInfo ExpectedStream = LeaveReplicationData.Streams[0].BaseDescription; ExpectedStream.ReplicationMap.ReplicatedObjects.Remove(RestoredObject1->TestObject); ExpectedStream.FrequencySettings.ObjectOverrides.Remove(RestoredObject1->TestObject); const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; }); TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == ExpectedStream); }); })
333 Вызывает It("When request has EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectsInStream, the object is included in the stream", [this] { RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectPropertiesInStream }, EConcertReplicationRestoreErrorCode::Success ); Client->GetClientReplicationManager() .QueryClientInfo({ { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()]; if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Expected client authority")); return; } TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestEqual(TEXT("Owns 1 object"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject })); TestEqual(TEXT("1 stream"), ClientInfo.Streams.Num(), 1); const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; }); TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == LeaveReplicationData.Streams[0].BaseDescription); }); })
359 Вызывает It("When request has EConcertReplicationAuthorityRestoreMode::AllOrNothing, the request fails", [this] { RestoreThenTestErrorCode({ .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::AllOrNothing }, EConcertReplicationRestoreErrorCode::AuthorityConflict); RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::None, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::AllOrNothing }, EConcertReplicationRestoreErrorCode::AuthorityConflict ); })
```

<a id="sym-148356"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 296 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301c02
```

Лямбда AST · строки 296–302

```
295 Захват лямбды — [this]
297 Вызывает InsertActivityData()
299 Объявляет — FReplicationClient& OtherClient = Server->ConnectClient();
300 Вызывает OtherClient.JoinReplication(RestoredObject1->CreateSenderArgs())
301 Вызывает OtherClient.GetClientReplicationManager().TakeAuthorityOver({ RestoredObject1->TestObject })
```

<a id="sym-148357"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 305 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301d02
```

Лямбда AST · строки 305–332

```
304 Захват лямбды — [this]
306 Вызывает RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::ExcludeAlreadyOwnedObjectPropertiesFromStream }, EConcertReplicationRestoreErrorCode::Success )
311 Вызывает Client->GetClientReplicationManager() .QueryClientInfo({ { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()]; if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Expected client authority")); return; } TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestEqual(TEXT("Owns 1 objects"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject })); TestEqual(TEXT("No streams"), ClientInfo.Streams.Num(), 1); FConcertBaseStreamInfo ExpectedStream = LeaveReplicationData.Streams[0].BaseDescription; ExpectedStream.ReplicationMap.ReplicatedObjects.Remove(RestoredObject1->TestObject); ExpectedStream.FrequencySettings.ObjectOverrides.Remove(RestoredObject1->TestObject); const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; }); TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == ExpectedStream); })
```

<a id="sym-148358"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301d02::__anon40d953301e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 314 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301d02::__anon40d953301e02(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 314–331

```
313 Захват лямбды — [this]
315 Объявляет — const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()];
316 Если (ClientInfo.Authority.Num() != 1)
318   Вызывает AddError(TEXT("Expected client authority"))
319   Завершает вызов без значения
321 Вызывает TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId)
322 Вызывает TestEqual(TEXT("Owns 1 objects"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1)
323 Вызывает TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject }))
325 Вызывает TestEqual(TEXT("No streams"), ClientInfo.Streams.Num(), 1)
326 Объявляет — FConcertBaseStreamInfo ExpectedStream = LeaveReplicationData.Streams[0].BaseDescription;
327 Вызывает ExpectedStream.ReplicationMap.ReplicatedObjects.Remove(RestoredObject1->TestObject)
328 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Remove(RestoredObject1->TestObject)
329 Объявляет — const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; });
330 Вызывает TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == ExpectedStream)
```

<a id="sym-148359"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301d02::__anon40d953301e02::__anon40d953301f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 329 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953301d02::__anon40d953301e02::__anon40d953301f02(const FConcertBaseStreamInfo& StreamInfo)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [this]
329 Возвращает StreamInfo.Identifier == RestoreStreamId
```

<a id="sym-148360"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 334 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302002
```

Лямбда AST · строки 334–358

```
333 Захват лямбды — [this]
335 Вызывает RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::StreamsAndAuthority, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::IncludeAlreadyOwnedObjectPropertiesInStream }, EConcertReplicationRestoreErrorCode::Success )
340 Вызывает Client->GetClientReplicationManager() .QueryClientInfo({ { Client->GetEndpointId() } }) .Next([this](FConcertReplication_QueryReplicationInfo_Response&& Response) { const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()]; if (ClientInfo.Authority.Num() != 1) { AddError(TEXT("Expected client authority")); return; } TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId); TestEqual(TEXT("Owns 1 object"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1); TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject })); TestEqual(TEXT("1 stream"), ClientInfo.Streams.Num(), 1); const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; }); TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == LeaveReplicationData.Streams[0].BaseDescription); })
```

<a id="sym-148361"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302002::__anon40d953302102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 343 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302002::__anon40d953302102(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 343–357

```
342 Захват лямбды — [this]
344 Объявляет — const FConcertQueriedClientInfo& ClientInfo = Response.ClientInfo[Client->GetEndpointId()];
345 Если (ClientInfo.Authority.Num() != 1)
347   Вызывает AddError(TEXT("Expected client authority"))
348   Завершает вызов без значения
350 Вызывает TestEqual(TEXT("Owns correct stream"), ClientInfo.Authority[0].StreamId, RestoreStreamId)
351 Вызывает TestEqual(TEXT("Owns 1 object"), ClientInfo.Authority[0].AuthoredObjects.Num(), 1)
352 Вызывает TestTrue(TEXT("Owns correct RestoredObject2"), ClientInfo.HasAuthority({ RestoreStreamId, RestoredObject2->TestObject }))
354 Вызывает TestEqual(TEXT("1 stream"), ClientInfo.Streams.Num(), 1)
355 Объявляет — const FConcertBaseStreamInfo* RestoreStreamInfo = ClientInfo.Streams.FindByPredicate([this](const FConcertBaseStreamInfo& StreamInfo){ return StreamInfo.Identifier == RestoreStreamId; });
356 Вызывает TestTrue(TEXT("Stream content"), RestoreStreamInfo && *RestoreStreamInfo == LeaveReplicationData.Streams[0].BaseDescription)
```

<a id="sym-148362"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302002::__anon40d953302102::__anon40d953302202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 355 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302002::__anon40d953302102::__anon40d953302202(const FConcertBaseStreamInfo& StreamInfo)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [this]
355 Возвращает StreamInfo.Identifier == RestoreStreamId
```

<a id="sym-148363"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 360 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953301b02::__anon40d953302302
```

Лямбда AST · строки 360–366

```
359 Захват лямбды — [this]
361 Вызывает RestoreThenTestErrorCode({ .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::AllOrNothing }, EConcertReplicationRestoreErrorCode::AuthorityConflict)
362 Вызывает RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::None, .AuthorityRestorationMode = EConcertReplicationAuthorityRestoreMode::AllOrNothing }, EConcertReplicationRestoreErrorCode::AuthorityConflict )
```

<a id="sym-148364"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953302402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 370 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953302402
```

Лямбда AST · строки 370–377

```
369 Захват лямбды — [this]
371 Вызывает InsertActivityData()
372 Вызывает Server->ConnectClient(MakeClientInfo())
373 Вызывает RestoreThenTestErrorCode( { .Flags = EConcertReplicationRestoreContentFlags::ValidateUniqueClient }, EConcertReplicationRestoreErrorCode::NameConflict )
```

<a id="sym-148365"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953302502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 379 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953302502
```

Лямбда AST · строки 379–385

```
378 Захват лямбды — [this]
380 Объявляет — constexpr int64 InvalidActivityId = 42;
381 Вызывает RestoreThenTestErrorCode( { .ActivityId = { InvalidActivityId } }, EConcertReplicationRestoreErrorCode::NoSuchActivity )
```

<a id="sym-148366"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953302602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 387 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentWithNoPreExistingSpec::Define::__anon40d953302602
```

Лямбда AST · строки 387–392

```
386 Захват лямбды — [this]
388 Вызывает RestoreThenTestErrorCode( { }, EConcertReplicationRestoreErrorCode::Success )
```

<a id="sym-148367"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::MakeClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 410 · function

```
FConcertClientInfo UE::ConcertSyncTests::Replication::RestoreContent::MakeClientInfo()
```

AST · строки 410–410

```
410 Возвращает FConcertClientInfo { .DeviceName = TEXT("MainDeviceName"), .DisplayName = TEXT("MainClientName") }
```

<a id="sym-148368"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::OriginalObjectName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 411 · function

```
FName UE::ConcertSyncTests::Replication::RestoreContent::OriginalObjectName()
```

Возвращает результат TEXT с аргументами "OriginalObjectName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает TEXT("OriginalObjectName")
```

<a id="sym-148369"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::RestoreObjectName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 412 · function

```
FName UE::ConcertSyncTests::Replication::RestoreContent::RestoreObjectName()
```

Возвращает результат TEXT с аргументами "OriginalObjectName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает TEXT("OriginalObjectName")
```

<a id="sym-148370"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 413 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FRestoreContentPropertiesSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148371"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPropertiesSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreContentWithNoPreexisting.spec.cpp, строка 416 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FRestoreContentPropertiesSpec::Define()
```

AST · строки 416–430

```
417 Пустое тело функции.
```

<a id="sym-148372"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 22 · function

```
FReplicationClient & UE::ConcertSyncTests::Replication::RestoreContent::ConnectClient()
```

Границы Ctags · строки 22–27

```
24 Объявляет — FReplicationClient& CreatedClient = Server->ConnectClient();
25 Вызывает SessionDatabase->SetEndpoint(CreatedClient.GetEndpointId(), { CreatedClient.GetClientInfo() })
26 Возвращает CreatedClient
```

<a id="sym-148373"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 28 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FRestoreMuteStateSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148374"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 31 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define()
```

AST · строки 31–120

```
33 Вызывает BeforeEach([this] { SessionDatabase = MakeUnique<FScopedSessionDatabase>(*this); const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; }; const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; }; ReplicationWorkspace = ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore); ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, ReplicationWorkspace.ToSharedRef()); Client = &ConnectClient(); Client->JoinReplication(ObjectReplicator->CreateSenderArgs()); })
51 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); SessionDatabase.Reset(); ReplicationWorkspace.Reset(); })
59 Вызывает Describe("If an object had been muted before rejoining session", [this] { BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.LeaveReplicationSession(); ReplicationManager.JoinReplicationSession({}); }); It("EConcertReplicationRestoreContentFlags::StreamsAndAuthority skips mute restoration", [this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::StreamsAndAuthority }); bool bReceivedResponse = false; ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); }); TestTrue(TEXT("Received response"), bReceivedResponse); }); It("EConcertReplicationRestoreContentFlags::All restores mute state", [this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::All }); bool bReceivedResponse = false; ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestTrue(TEXT("ExplicitlyMutedObjects.Contains(TestObject)"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); }); TestTrue(TEXT("Received response"), bReceivedResponse); }); })
102 Вызывает It("If object had been muted and then unmuted, then the object is not muted when rejoining", [this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.UnmuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.LeaveReplicationSession(); ReplicationManager.JoinReplicationSession({}); ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::All }); bool bReceivedResponse = false; ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
```

<a id="sym-148375"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 34 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60102
```

Лямбда AST · строки 34–50

```
33 Захват лямбды — [this]
35 Записывает в SessionDatabase значение MakeUnique<FScopedSessionDatabase>(*this)
36 Объявляет — const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; };
42 Объявляет — const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; };
43 Записывает в ReplicationWorkspace значение ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore)
45 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
46 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, ReplicationWorkspace.ToSharedRef())
47 Записывает в Client значение &ConnectClient()
49 Вызывает Client->JoinReplication(ObjectReplicator->CreateSenderArgs())
```

<a id="sym-148376"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60102::__anoncb47f1c60202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 37 · function

```
TOptional<FConcertSessionClientInfo> UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60102::__anoncb47f1c60202(const FGuid& EndpointId)
```

Лямбда AST · строки 37–41

```
36 Захват лямбды — [this]
38 Объявляет — FConcertSessionClientInfo Info;
39 Объявляет — const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info);
40 Возвращает bFound ? Info : TOptional<FConcertSessionClientInfo>{}
```

<a id="sym-148377"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60102::__anoncb47f1c60302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 42 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60102::__anoncb47f1c60302(const FGuid& EndpointId)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает false
```

<a id="sym-148378"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 52 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60402
```

Лямбда AST · строки 52–57

```
51 Захват лямбды — [this]
53 Вызывает Server.Reset()
54 Вызывает ObjectReplicator.Reset()
55 Вызывает SessionDatabase.Reset()
56 Вызывает ReplicationWorkspace.Reset()
```

<a id="sym-148379"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 60 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502
```

Лямбда AST · строки 60–100

```
59 Захват лямбды — [this]
61 Вызывает BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.LeaveReplicationSession(); ReplicationManager.JoinReplicationSession({}); })
70 Вызывает It("EConcertReplicationRestoreContentFlags::StreamsAndAuthority skips mute restoration", [this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::StreamsAndAuthority }); bool bReceivedResponse = false; ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
85 Вызывает It("EConcertReplicationRestoreContentFlags::All restores mute state", [this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::All }); bool bReceivedResponse = false; ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestTrue(TEXT("ExplicitlyMutedObjects.Contains(TestObject)"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); }); TestTrue(TEXT("Received response"), bReceivedResponse); })
```

<a id="sym-148380"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 62 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60602
```

Лямбда AST · строки 62–68

```
61 Захват лямбды — [this]
63 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
65 Вызывает ReplicationManager.MuteObjects({ ObjectReplicator->TestObject })
66 Вызывает ReplicationManager.LeaveReplicationSession()
67 Вызывает ReplicationManager.JoinReplicationSession({})
```

<a id="sym-148381"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 71 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60702
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — [this]
72 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
73 Вызывает ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::StreamsAndAuthority })
75 Объявляет — bool bReceivedResponse = false;
76 Вызывает ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); })
82 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148382"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60702::__anoncb47f1c60802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 78 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60702::__anoncb47f1c60802(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 78–81

```
77 Захват лямбды — [this, &bReceivedResponse]
79 Записывает в bReceivedResponse значение true
80 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0)
```

<a id="sym-148383"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 86 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60902
```

Лямбда AST · строки 86–99

```
85 Захват лямбды — [this]
87 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
88 Вызывает ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::All })
90 Объявляет — bool bReceivedResponse = false;
91 Вызывает ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1); TestTrue(TEXT("ExplicitlyMutedObjects.Contains(TestObject)"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject)); })
98 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148384"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60902::__anoncb47f1c60a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 93 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60502::__anoncb47f1c60902::__anoncb47f1c60a02(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 93–97

```
92 Захват лямбды — [this, &bReceivedResponse]
94 Записывает в bReceivedResponse значение true
95 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 1)
96 Вызывает TestTrue(TEXT("ExplicitlyMutedObjects.Contains(TestObject)"), Response.ExplicitlyMutedObjects.Contains(ObjectReplicator->TestObject))
```

<a id="sym-148385"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 103 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60b02
```

Лямбда AST · строки 103–119

```
102 Захват лямбды — [this]
104 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
105 Вызывает ReplicationManager.MuteObjects({ ObjectReplicator->TestObject })
106 Вызывает ReplicationManager.UnmuteObjects({ ObjectReplicator->TestObject })
107 Вызывает ReplicationManager.LeaveReplicationSession()
108 Вызывает ReplicationManager.JoinReplicationSession({})
109 Вызывает ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::All })
111 Объявляет — bool bReceivedResponse = false;
112 Вызывает ReplicationManager.QueryMuteState() .Next([this, &bReceivedResponse](FConcertReplication_QueryMuteState_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0); })
118 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
```

<a id="sym-148386"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60b02::__anoncb47f1c60c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteState.spec.cpp, строка 114 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSpec::Define::__anoncb47f1c60b02::__anoncb47f1c60c02(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [this, &bReceivedResponse]
115 Записывает в bReceivedResponse значение true
116 Вызывает TestEqual(TEXT("ExplicitlyMutedObjects.Num()"), Response.ExplicitlyMutedObjects.Num(), 0)
```

<a id="sym-148387"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 26 · function

```
FReplicationClient & UE::ConcertSyncTests::Replication::RestoreContent::ConnectClient()
```

Границы Ctags · строки 26–31

```
28 Объявляет — FReplicationClient& CreatedClient = Server->ConnectClient();
29 Вызывает SessionDatabase->SetEndpoint(CreatedClient.GetEndpointId(), { CreatedClient.GetClientInfo() })
30 Возвращает CreatedClient
```

<a id="sym-148388"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 32 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FRestoreMuteStateSyncControlSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148389"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 35 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define()
```

AST · строки 35–130

```
37 Вызывает BeforeEach([this] { SessionDatabase = MakeUnique<FScopedSessionDatabase>(*this); const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; }; const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; }; ReplicationWorkspace = ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore); ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, ReplicationWorkspace.ToSharedRef()); SenderClient = &ConnectClient(); ReceiverClient = &ConnectClient(); SenderClient->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId)); ReceiverClient->JoinReplicationAsListener({ ObjectReplicator->TestObject }); })
57 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); SessionDatabase.Reset(); ReplicationWorkspace.Reset(); })
65 Вызывает It("If object had been muted, rejoining session does not grant sync control", [this] { IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager(); ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject }); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.LeaveReplicationSession(); ReplicationManager.JoinReplicationSession({}); const FConcertObjectInStreamID ObjectInStreamID{ StreamId, ObjectReplicator->TestObject }; bool bReceivedResponse = false; ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::All }) .Next([this, &ObjectInStreamID, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* bHasSyncControl = Response.SyncControl.NewControlStates.Find(ObjectInStreamID); TestTrue(TEXT("Object does not have sync control"), bHasSyncControl && !*bHasSyncControl); }); TestTrue(TEXT("Received response"), bReceivedResponse); TestFalse(TEXT("!HasSyncControl(TestObject)"), ReplicationManager.HasSyncControl(ObjectInStreamID)); })
88 Вызывает Describe("If object had not been muted", [this] { BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager(); ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject }); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.UnmuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.LeaveReplicationSession(); ReplicationManager.JoinReplicationSession({}); }); It("Rejoining session grant sync control", [this] { IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager(); const FConcertObjectInStreamID ObjectInStreamID{ StreamId, ObjectReplicator->TestObject }; bool bReceivedResponse = false; ReplicationManager .RestoreContent({ EConcertReplicationRestoreContentFlags::All }) .Next([this, &ObjectInStreamID, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* bHasSyncControl = Response.SyncControl.NewControlStates.Find(ObjectInStreamID); TestTrue(TEXT("Object has sync control"), bHasSyncControl && *bHasSyncControl); }); TestTrue(TEXT("Received response"), bReceivedResponse); TestTrue(TEXT("HasSyncControl(TestObject)"), ReplicationManager.HasSyncControl(ObjectInStreamID)); }); It("Can replicate object after rejoining", [this] { SenderClient->GetClientReplicationManager().RestoreContent({ EConcertReplicationRestoreContentFlags::All }); SenderClient->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ReceiverClient->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *SenderClient, *Server, *ReceiverClient }, { StreamId }); ObjectReplicator->TestValuesWereReplicated(*this); }); })
```

<a id="sym-148390"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 38 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840102
```

Лямбда AST · строки 38–56

```
37 Захват лямбды — [this]
39 Записывает в SessionDatabase значение MakeUnique<FScopedSessionDatabase>(*this)
40 Объявляет — const auto FindSessionClient = [this](const FGuid& EndpointId) -> TOptional<FConcertSessionClientInfo> { FConcertSessionClientInfo Info; const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info); return bFound ? Info : TOptional<FConcertSessionClientInfo>{}; };
46 Объявляет — const auto ShouldIgnoreClientActivityOnRestore = [](const FGuid& EndpointId){ return false; };
47 Записывает в ReplicationWorkspace значение ConcertSyncServer::TestInterface::CreateReplicationWorkspace(*SessionDatabase, FindSessionClient, ShouldIgnoreClientActivityOnRestore)
49 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
50 Записывает в Server значение MakeUnique<FReplicationServer>(*this, EConcertSyncSessionFlags::Default_MultiUserSession, ReplicationWorkspace.ToSharedRef())
51 Записывает в SenderClient значение &ConnectClient()
52 Записывает в ReceiverClient значение &ConnectClient()
54 Вызывает SenderClient->JoinReplication(ObjectReplicator->CreateSenderArgs(StreamId))
55 Вызывает ReceiverClient->JoinReplicationAsListener({ ObjectReplicator->TestObject })
```

<a id="sym-148391"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840102::__anonbe59db840202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 41 · function

```
TOptional<FConcertSessionClientInfo> UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840102::__anonbe59db840202(const FGuid& EndpointId)
```

Лямбда AST · строки 41–45

```
40 Захват лямбды — [this]
42 Объявляет — FConcertSessionClientInfo Info;
43 Объявляет — const bool bFound = Server->GetServerSessionMock()->FindSessionClient(EndpointId, Info);
44 Возвращает bFound ? Info : TOptional<FConcertSessionClientInfo>{}
```

<a id="sym-148392"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840102::__anonbe59db840302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 46 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840102::__anonbe59db840302(const FGuid& EndpointId)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает false
```

<a id="sym-148393"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 58 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840402
```

Лямбда AST · строки 58–63

```
57 Захват лямбды — [this]
59 Вызывает Server.Reset()
60 Вызывает ObjectReplicator.Reset()
61 Вызывает SessionDatabase.Reset()
62 Вызывает ReplicationWorkspace.Reset()
```

<a id="sym-148394"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 66 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840502
```

Лямбда AST · строки 66–86

```
65 Захват лямбды — [this]
67 Объявляет — IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager();
68 Вызывает ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject })
69 Вызывает ReplicationManager.MuteObjects({ ObjectReplicator->TestObject })
70 Вызывает ReplicationManager.LeaveReplicationSession()
71 Вызывает ReplicationManager.JoinReplicationSession({})
73 Объявляет — const FConcertObjectInStreamID ObjectInStreamID{ StreamId, ObjectReplicator->TestObject };
74 Объявляет — bool bReceivedResponse = false;
75 Вызывает ReplicationManager.RestoreContent({ EConcertReplicationRestoreContentFlags::All }) .Next([this, &ObjectInStreamID, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* bHasSyncControl = Response.SyncControl.NewControlStates.Find(ObjectInStreamID); TestTrue(TEXT("Object does not have sync control"), bHasSyncControl && !*bHasSyncControl); })
84 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
85 Вызывает TestFalse(TEXT("!HasSyncControl(TestObject)"), ReplicationManager.HasSyncControl(ObjectInStreamID))
```

<a id="sym-148395"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840502::__anonbe59db840602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 77 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840502::__anonbe59db840602(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [this, &ObjectInStreamID, &bReceivedResponse]
78 Записывает в bReceivedResponse значение true
79 Вызывает TestEqual(TEXT("NewControlStates.Num()"), Response.SyncControl.NewControlStates.Num(), 1)
81 Объявляет — const bool* bHasSyncControl = Response.SyncControl.NewControlStates.Find(ObjectInStreamID);
82 Вызывает TestTrue(TEXT("Object does not have sync control"), bHasSyncControl && !*bHasSyncControl)
```

<a id="sym-148396"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 89 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702
```

Лямбда AST · строки 89–129

```
88 Захват лямбды — [this]
90 Вызывает BeforeEach([this] { IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager(); ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject }); ReplicationManager.MuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.UnmuteObjects({ ObjectReplicator->TestObject }); ReplicationManager.LeaveReplicationSession(); ReplicationManager.JoinReplicationSession({}); })
100 Вызывает It("Rejoining session grant sync control", [this] { IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager(); const FConcertObjectInStreamID ObjectInStreamID{ StreamId, ObjectReplicator->TestObject }; bool bReceivedResponse = false; ReplicationManager .RestoreContent({ EConcertReplicationRestoreContentFlags::All }) .Next([this, &ObjectInStreamID, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* bHasSyncControl = Response.SyncControl.NewControlStates.Find(ObjectInStreamID); TestTrue(TEXT("Object has sync control"), bHasSyncControl && *bHasSyncControl); }); TestTrue(TEXT("Received response"), bReceivedResponse); TestTrue(TEXT("HasSyncControl(TestObject)"), ReplicationManager.HasSyncControl(ObjectInStreamID)); })
120 Вызывает It("Can replicate object after rejoining", [this] { SenderClient->GetClientReplicationManager().RestoreContent({ EConcertReplicationRestoreContentFlags::All }); SenderClient->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ReceiverClient->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); ObjectReplicator->SimulateSendObjectToReceiver(*this, { *SenderClient, *Server, *ReceiverClient }, { StreamId }); ObjectReplicator->TestValuesWereReplicated(*this); })
```

<a id="sym-148397"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 91 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840802
```

Лямбда AST · строки 91–98

```
90 Захват лямбды — [this]
92 Объявляет — IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager();
93 Вызывает ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject })
94 Вызывает ReplicationManager.MuteObjects({ ObjectReplicator->TestObject })
95 Вызывает ReplicationManager.UnmuteObjects({ ObjectReplicator->TestObject })
96 Вызывает ReplicationManager.LeaveReplicationSession()
97 Вызывает ReplicationManager.JoinReplicationSession({})
```

<a id="sym-148398"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 101 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840902
```

Лямбда AST · строки 101–118

```
100 Захват лямбды — [this]
102 Объявляет — IConcertClientReplicationManager& ReplicationManager = SenderClient->GetClientReplicationManager();
103 Объявляет — const FConcertObjectInStreamID ObjectInStreamID{ StreamId, ObjectReplicator->TestObject };
105 Объявляет — bool bReceivedResponse = false;
106 Вызывает ReplicationManager .RestoreContent({ EConcertReplicationRestoreContentFlags::All }) .Next([this, &ObjectInStreamID, &bReceivedResponse](FConcertReplication_RestoreContent_Response&& Response) { bReceivedResponse = true; TestEqual(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.NewControlStates.Num(), 1); const bool* bHasSyncControl = Response.SyncControl.NewControlStates.Find(ObjectInStreamID); TestTrue(TEXT("Object has sync control"), bHasSyncControl && *bHasSyncControl); })
116 Вызывает TestTrue(TEXT("Received response"), bReceivedResponse)
117 Вызывает TestTrue(TEXT("HasSyncControl(TestObject)"), ReplicationManager.HasSyncControl(ObjectInStreamID))
```

<a id="sym-148399"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840902::__anonbe59db840a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 109 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840902::__anonbe59db840a02(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 109–115

```
108 Захват лямбды — [this, &ObjectInStreamID, &bReceivedResponse]
110 Записывает в bReceivedResponse значение true
111 Вызывает TestEqual(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.NewControlStates.Num(), 1)
113 Объявляет — const bool* bHasSyncControl = Response.SyncControl.NewControlStates.Find(ObjectInStreamID);
114 Вызывает TestTrue(TEXT("Object has sync control"), bHasSyncControl && *bHasSyncControl)
```

<a id="sym-148400"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Restore/RestoreMuteStateSyncControl.spec.cpp, строка 121 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FRestoreMuteStateSyncControlSpec::Define::__anonbe59db840702::__anonbe59db840b02
```

Лямбда AST · строки 121–128

```
120 Захват лямбды — [this]
122 Вызывает SenderClient->GetClientReplicationManager().RestoreContent({ EConcertReplicationRestoreContentFlags::All })
124 Вызывает SenderClient->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
125 Вызывает ReceiverClient->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
126 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, { *SenderClient, *Server, *ReceiverClient }, { StreamId })
127 Вызывает ObjectReplicator->TestValuesWereReplicated(*this)
```

<a id="sym-148401"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 22 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FChangeStreamSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148402"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 30 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define()
```

AST · строки 30–100

```
32 Вызывает BeforeEach([this] { FooObject = MakeUnique<FObjectTestReplicator>(TEXT("Foo")); BarObject = MakeUnique<FObjectTestReplicator>(TEXT("Bar")); Server = MakeUnique<FReplicationServer>(*this); Client = &Server->ConnectClient(); Client->JoinReplication(); })
41 Вызывает AfterEach([this] { Server.Reset(); BarObject.Reset(); FooObject.Reset(); })
48 Вызывает It("Replace stream content", [this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = { FooObject->CreateStream(StreamId) } }); const FConcertReplicationStream BarStream = BarObject->CreateStream(StreamId); const FConcertReplication_ChangeStream_Request ReplaceWithBarRequest { .StreamsToAdd = { BarStream }, .StreamsToRemove = { StreamId } }; bool bReceivedStreamResponse = false; ReplicationManager .ChangeStream(ReplaceWithBarRequest) .Next([this, &bReceivedStreamResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedStreamResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); }); TestTrue(TEXT("bReceivedResponse"), bReceivedStreamResponse); bool bReceivedQueryResponse = false; ReplicationManager .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this, &bReceivedQueryResponse, &BarStream](FConcertReplication_QueryReplicationInfo_Response&& Response) { bReceivedQueryResponse = true; const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId()); TestTrue(TEXT("Client info"), ClientInfo && ClientInfo->Streams.Num() == 1 && ClientInfo->Streams[0] == BarStream.BaseDescription); }); TestTrue(TEXT("bReceivedQueryResponse"), bReceivedStreamResponse); })
83 Вызывает It("When a request tries to create an empty stream, the request fails", [this] { AddExpectedError(TEXT("Rejecting ChangeStream request from")); bool bReceivedResponse = false; IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager .ChangeStream({ .StreamsToAdd = { FConcertReplicationStream{ .BaseDescription = { .Identifier = StreamId } } } }) .Next([this, &bReceivedResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedResponse = true; TestFalse(TEXT("Failure"), Response.IsSuccess()); TestEqual(TEXT("FailedStreamCreation.Num()"), Response.FailedStreamCreation.Num(), 1); TestTrue(TEXT("FailedStreamCreation.Contains(StreamId)"), Response.FailedStreamCreation.Contains(StreamId)); }); TestTrue(TEXT("bReceivedResponse"), bReceivedResponse); })
```

<a id="sym-148403"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 33 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00102
```

Лямбда AST · строки 33–40

```
32 Захват лямбды — [this]
34 Записывает в FooObject значение MakeUnique<FObjectTestReplicator>(TEXT("Foo"))
35 Записывает в BarObject значение MakeUnique<FObjectTestReplicator>(TEXT("Bar"))
37 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
38 Записывает в Client значение &Server->ConnectClient()
39 Вызывает Client->JoinReplication()
```

<a id="sym-148404"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 42 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00202
```

Лямбда AST · строки 42–46

```
41 Захват лямбды — [this]
43 Вызывает Server.Reset()
44 Вызывает BarObject.Reset()
45 Вызывает FooObject.Reset()
```

<a id="sym-148405"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 49 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00302
```

Лямбда AST · строки 49–81

```
48 Захват лямбды — [this]
50 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
51 Вызывает ReplicationManager.ChangeStream({ .StreamsToAdd = { FooObject->CreateStream(StreamId) } })
53 Объявляет — const FConcertReplicationStream BarStream = BarObject->CreateStream(StreamId);
54 Объявляет — const FConcertReplication_ChangeStream_Request ReplaceWithBarRequest { .StreamsToAdd = { BarStream }, .StreamsToRemove = { StreamId } };
59 Объявляет — bool bReceivedStreamResponse = false;
60 Вызывает ReplicationManager .ChangeStream(ReplaceWithBarRequest) .Next([this, &bReceivedStreamResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedStreamResponse = true; TestTrue(TEXT("Success"), Response.IsSuccess()); })
67 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedStreamResponse)
69 Объявляет — bool bReceivedQueryResponse = false;
70 Вызывает ReplicationManager .QueryClientInfo({ .ClientEndpointIds = { Client->GetEndpointId() } }) .Next([this, &bReceivedQueryResponse, &BarStream](FConcertReplication_QueryReplicationInfo_Response&& Response) { bReceivedQueryResponse = true; const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId()); TestTrue(TEXT("Client info"), ClientInfo && ClientInfo->Streams.Num() == 1 && ClientInfo->Streams[0] == BarStream.BaseDescription); })
80 Вызывает TestTrue(TEXT("bReceivedQueryResponse"), bReceivedStreamResponse)
```

<a id="sym-148406"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00302::__anoncbe0c8c00402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 63 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00302::__anoncbe0c8c00402(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [this, &bReceivedStreamResponse]
64 Записывает в bReceivedStreamResponse значение true
65 Вызывает TestTrue(TEXT("Success"), Response.IsSuccess())
```

<a id="sym-148407"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00302::__anoncbe0c8c00502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 73 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00302::__anoncbe0c8c00502(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 73–79

```
72 Захват лямбды — [this, &bReceivedQueryResponse, &BarStream]
74 Записывает в bReceivedQueryResponse значение true
76 Объявляет — const FConcertQueriedClientInfo* ClientInfo = Response.ClientInfo.Find(Client->GetEndpointId());
77 Вызывает TestTrue(TEXT("Client info"), ClientInfo && ClientInfo->Streams.Num() == 1 && ClientInfo->Streams[0] == BarStream.BaseDescription)
```

<a id="sym-148408"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 84 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00602
```

Лямбда AST · строки 84–99

```
83 Захват лямбды — [this]
85 Вызывает AddExpectedError(TEXT("Rejecting ChangeStream request from"))
87 Объявляет — bool bReceivedResponse = false;
88 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
89 Вызывает ReplicationManager .ChangeStream({ .StreamsToAdd = { FConcertReplicationStream{ .BaseDescription = { .Identifier = StreamId } } } }) .Next([this, &bReceivedResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedResponse = true; TestFalse(TEXT("Failure"), Response.IsSuccess()); TestEqual(TEXT("FailedStreamCreation.Num()"), Response.FailedStreamCreation.Num(), 1); TestTrue(TEXT("FailedStreamCreation.Contains(StreamId)"), Response.FailedStreamCreation.Contains(StreamId)); })
98 Вызывает TestTrue(TEXT("bReceivedResponse"), bReceivedResponse)
```

<a id="sym-148409"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00602::__anoncbe0c8c00702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/ChangeStream.spec.cpp, строка 92 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FChangeStreamSpec::Define::__anoncbe0c8c00602::__anoncbe0c8c00702(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 92–97

```
91 Захват лямбды — [this, &bReceivedResponse]
93 Записывает в bReceivedResponse значение true
94 Вызывает TestFalse(TEXT("Failure"), Response.IsSuccess())
95 Вызывает TestEqual(TEXT("FailedStreamCreation.Num()"), Response.FailedStreamCreation.Num(), 1)
96 Вызывает TestTrue(TEXT("FailedStreamCreation.Contains(StreamId)"), Response.FailedStreamCreation.Contains(StreamId))
```

<a id="sym-148410"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamAuthorityInterplay.spec.cpp, строка 21 · prototype

```
UE::ConcertSyncTests::Replication::RestoreContent::END_DEFINE_SPEC(FStreamAuthorityInterplaySpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148411"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamAuthorityInterplay.spec.cpp, строка 29 · function

```
void UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define()
```

AST · строки 29–54

```
31 Вызывает BeforeEach([this] { ObjectReplicator = MakeUnique<FObjectTestReplicator>(); Server = MakeUnique<FReplicationServer>(*this); Client = &Server->ConnectClient(); Client->JoinReplication(); })
39 Вызывает AfterEach([this] { Server.Reset(); ObjectReplicator.Reset(); })
45 Вызывает It("Removing stream also removes authority locally", [this] { IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager(); ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } }); ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject }); ReplicationManager.ChangeStream({ .StreamsToRemove = { StreamId } }); TestEqual(TEXT("Clients updated local authority cache to 0"), ReplicationManager.GetClientOwnedObjects().Num(), 0); })
```

<a id="sym-148412"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define::__anon1182943b0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamAuthorityInterplay.spec.cpp, строка 32 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define::__anon1182943b0102
```

Лямбда AST · строки 32–38

```
31 Захват лямбды — [this]
33 Записывает в ObjectReplicator значение MakeUnique<FObjectTestReplicator>()
34 Записывает в Server значение MakeUnique<FReplicationServer>(*this)
35 Записывает в Client значение &Server->ConnectClient()
36 Вызывает Client->JoinReplication()
```

<a id="sym-148413"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define::__anon1182943b0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamAuthorityInterplay.spec.cpp, строка 40 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define::__anon1182943b0202
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [this]
41 Вызывает Server.Reset()
42 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148414"></a>

## UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define::__anon1182943b0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamAuthorityInterplay.spec.cpp, строка 46 · function

```
UE::ConcertSyncTests::Replication::RestoreContent::FStreamAuthorityInterplaySpec::Define::__anon1182943b0302
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — [this]
47 Объявляет — IConcertClientReplicationManager& ReplicationManager = Client->GetClientReplicationManager();
48 Вызывает ReplicationManager.ChangeStream({ .StreamsToAdd = { ObjectReplicator->CreateStream(StreamId) } })
49 Вызывает ReplicationManager.TakeAuthorityOver({ ObjectReplicator->TestObject })
50 Вызывает ReplicationManager.ChangeStream({ .StreamsToRemove = { StreamId } })
52 Вызывает TestEqual(TEXT("Clients updated local authority cache to 0"), ReplicationManager.GetClientOwnedObjects().Num(), 0)
```

<a id="sym-148415"></a>

## UE::ConcertSyncTests::Replication::Stream::FSimpleChangeStream::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 19 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FSimpleChangeStream::RunTest(const FString & Parameters)
```

AST · строки 19–53

```
21 Объявляет — using namespace ConcertSyncClient::Replication;
24 Объявляет — UTestReflectionObject* TestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
25 Объявляет — auto[InitialStreamId, InitialStream] = CreateFloatPropertyStream(*TestObject);
26 Записывает в SenderArgs.Streams значение { InitialStream }
27 Вызывает SetUpClientAndServer()
30 Объявляет — FConcertPropertySelection& ChangedInitialProperties = GetPropertySelection(InitialStream, *TestObject);
31 Вызывает AddVectorProperty(ChangedInitialProperties)
32 Объявляет — FConcertReplication_ChangeStream_Request ModifyRequest;
33 Вызывает ModifyRequest.ObjectsToPut.Add({ InitialStreamId, TestObject }, { ChangedInitialProperties })
34 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("ModifyRequest"), ModifyRequest, { InitialStream.BaseDescription })
37 Объявляет — auto[DynamicStreamId, DynamicStream] = CreateFloatPropertyStream(*TestObject);
38 Объявляет — FConcertReplication_ChangeStream_Request DynamicCreationRequest;
39 Вызывает DynamicCreationRequest.StreamsToAdd.Add(DynamicStream)
40 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("DynamicCreationRequest"), DynamicCreationRequest, { InitialStream.BaseDescription, DynamicStream.BaseDescription })
43 Объявляет — FConcertReplication_ChangeStream_Request RemoveStreamRequest;
44 Вызывает RemoveStreamRequest.StreamsToRemove.Add(InitialStreamId)
45 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("RemoveStreamRequest"), RemoveStreamRequest, { DynamicStream.BaseDescription })
48 Объявляет — FConcertReplication_ChangeStream_Request RemoveObjectRequest;
49 Вызывает RemoveObjectRequest.ObjectsToRemove.Add({ DynamicStreamId, TestObject })
50 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("RemoveObjectRequest"), RemoveObjectRequest, {})
52 Возвращает true
```

<a id="sym-148416"></a>

## UE::ConcertSyncTests::Replication::Stream::FChangeStreamWithOverlappingProperties::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 57 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FChangeStreamWithOverlappingProperties::RunTest(const FString & Parameters)
```

AST · строки 57–97

```
59 Объявляет — using namespace ConcertSyncClient::Replication;
62 Объявляет — UTestReflectionObject* TestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
63 Вызывает SetUpClientAndServer()
66 Объявляет — auto[FloatStreamID, FloatStream] = CreateFloatPropertyStream(*TestObject);
67 Объявляет — FConcertReplication_ChangeStream_Request CreateFloatStreamRequest;
68 Вызывает CreateFloatStreamRequest.StreamsToAdd.Add(FloatStream)
69 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("CreateFloatStreamRequest"), CreateFloatStreamRequest, { FloatStream.BaseDescription })
71 Объявляет — auto[VectorFloatStreamID, VectorFloatStream] = CreateVectorPropertyStream(*TestObject);
72 Объявляет — FConcertReplication_ChangeStream_Request CreateVectorFloatStreamRequest;
73 Вызывает CreateVectorFloatStreamRequest.StreamsToAdd.Add(VectorFloatStream)
74 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("CreateVectorFloatStreamRequest"), CreateVectorFloatStreamRequest, { FloatStream.BaseDescription, VectorFloatStream.BaseDescription })
77 Объявляет — bool bTookAuthority = false;
78 Объявляет — FConcertReplication_ChangeAuthority_Request TakeAuthorityRequest;
79 Вызывает TakeAuthorityRequest.TakeAuthority.Add(TestObject, FConcertStreamArray{{ FloatStreamID, VectorFloatStreamID }})
80 Вызывает ClientReplicationManager_Sender->RequestAuthorityChange({ TakeAuthorityRequest }) .Next([this, &bTookAuthority](FConcertReplication_ChangeAuthority_Response&& Response) { bTookAuthority = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestTrue(TEXT("Authority request > Success"), Response.RejectedObjects.IsEmpty()); })
87 Вызывает TestTrue(TEXT("Authority request > Received response"), bTookAuthority)
90 Объявляет — FConcertReplication_ChangeStream_Request AppendFloatRequest;
91 Объявляет — FConcertPropertySelection& NewSelection = GetPropertySelection(VectorFloatStream, *TestObject);
92 Вызывает AddFloatProperty(NewSelection)
93 Вызывает AppendFloatRequest.ObjectsToPut.Add(FConcertObjectInStreamID{ VectorFloatStreamID, TestObject }, FConcertReplication_ChangeStream_PutObject{ NewSelection })
94 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("AppendFloatRequest"), AppendFloatRequest, { FloatStream.BaseDescription, VectorFloatStream.BaseDescription })
96 Возвращает true
```

<a id="sym-148417"></a>

## UE::ConcertSyncTests::Replication::Stream::FChangeStreamWithOverlappingProperties::RunTest::__anon9b63d8620102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 82 · function

```
UE::ConcertSyncTests::Replication::Stream::FChangeStreamWithOverlappingProperties::RunTest::__anon9b63d8620102(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [this, &bTookAuthority]
83 Записывает в bTookAuthority значение true
84 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
85 Вызывает TestTrue(TEXT("Authority request > Success"), Response.RejectedObjects.IsEmpty())
```

<a id="sym-148418"></a>

## UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 104 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest(const FString & Parameters)
```

AST · строки 104–186

```
106 Объявляет — using namespace ConcertSyncClient::Replication;
109 Объявляет — UTestReflectionObject* TestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
110 Вызывает SetUpClientAndServer()
113 Объявляет — auto[SenderStreamID, SenderStream] = CreateFloatPropertyStream(*TestObject);
114 Объявляет — FConcertReplication_ChangeStream_Request CreateFloatStreamRequest;
115 Вызывает CreateFloatStreamRequest.StreamsToAdd.Add(SenderStream)
116 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("CreateFloatStreamRequest"), CreateFloatStreamRequest, { SenderStream.BaseDescription })
119 Объявляет — bool bSenderTookAuthority = false;
120 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObject }) .Next([this, &bSenderTookAuthority](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderTookAuthority = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestEqual(TEXT("Sender > No rejection taking authority"), Response.RejectedObjects.Num(), 0); })
127 Вызывает TestTrue(TEXT("Sender > Received response taking authority"), bSenderTookAuthority)
130 Объявляет — auto[ReceiverStreamID, ReceiverStream] = CreateVectorPropertyStream(*TestObject);
131 Объявляет — FConcertReplication_ChangeStream_Request CreateVectorStreamRequest;
132 Вызывает CreateVectorStreamRequest.StreamsToAdd.Add(ReceiverStream)
133 Объявляет — bool bAddedVectorStream = false;
134 Вызывает ClientReplicationManager_Receiver->ChangeStream(CreateVectorStreamRequest) .Next([this, &bAddedVectorStream](FConcertReplication_ChangeStream_Response&& Response) { bAddedVectorStream = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestTrue(TEXT("Vector Stream > Success"), Response.IsSuccess()); })
141 Вызывает TestTrue(TEXT("Vector Stream> Received response"), bAddedVectorStream)
145 Объявляет — bool bReceiverTookAuthority = false;
146 Вызывает ClientReplicationManager_Receiver->TakeAuthorityOver({ TestObject }) .Next([this, &bReceiverTookAuthority](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bReceiverTookAuthority = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestEqual(TEXT("Receiver > No rejection taking authority"), Response.RejectedObjects.Num(), 0); })
153 Вызывает TestTrue(TEXT("Receiver > Received response taking authority"), bReceiverTookAuthority)
156 Объявляет — const FConcertObjectInStreamID TestObjectInReceiverStreamId { ReceiverStreamID, TestObject };
157 Объявляет — FConcertReplication_ChangeStream_Request AddFloatToStreamRequest;
158 Объявляет — FConcertPropertySelection NewSelection = GetPropertySelection(ReceiverStream, *TestObject);
159 Вызывает AddFloatProperty(NewSelection)
160 Вызывает AddFloatToStreamRequest.ObjectsToPut.Add(TestObjectInReceiverStreamId, { NewSelection })
161 Объявляет — bool bReceivedResponseAddingFloat = false;
164 Вызывает AddExpectedError(TEXT("Rejecting ChangeStream"))
165 Вызывает ClientReplicationManager_Receiver->ChangeStream(AddFloatToStreamRequest) .Next([this, TestObject, TheSenderStreamID = SenderStreamID, &TestObjectInReceiverStreamId, &bReceivedResponseAddingFloat](FConcertReplication_ChangeStream_Response&& Response) { bReceivedResponseAddingFloat = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestEqual(TEXT("Append Float > 1 conflict"), Response.AuthorityConflicts.Num(), 1); if (const FConcertReplicatedObjectId* ConflictingObject = Response.AuthorityConflicts.Find(TestObjectInReceiverStreamId)) { TestEqual(TEXT("Append float > Conflict > Sender Stream correct"), ConflictingObject->StreamId, TheSenderStreamID); TestEqual(TEXT("Append float > Conflict > Object correct"), ConflictingObject->Object, FSoftObjectPath(TestObject)); TestEqual(TEXT("Append float > Conflict > Endpoint ID correct"), ConflictingObject->SenderEndpointId, Client_Sender->ClientSessionMock->GetSessionClientEndpointId()); } else { AddError(TEXT("Expected to find an authority object conflict for TestObject")); } TestTrue(TEXT("Append Float > Failure"), Response.IsFailure()); })
183 Вызывает TestTrue(TEXT("Append Float > Received response"), bReceivedResponseAddingFloat)
185 Возвращает true
```

<a id="sym-148419"></a>

## UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 122 · function

```
UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620202(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — [this, &bSenderTookAuthority]
123 Записывает в bSenderTookAuthority значение true
124 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
125 Вызывает TestEqual(TEXT("Sender > No rejection taking authority"), Response.RejectedObjects.Num(), 0)
```

<a id="sym-148420"></a>

## UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 136 · function

```
UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620302(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 136–140

```
135 Захват лямбды — [this, &bAddedVectorStream]
137 Записывает в bAddedVectorStream значение true
138 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
139 Вызывает TestTrue(TEXT("Vector Stream > Success"), Response.IsSuccess())
```

<a id="sym-148421"></a>

## UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 148 · function

```
UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620402(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 148–152

```
147 Захват лямбды — [this, &bReceiverTookAuthority]
149 Записывает в bReceiverTookAuthority значение true
150 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
151 Вызывает TestEqual(TEXT("Receiver > No rejection taking authority"), Response.RejectedObjects.Num(), 0)
```

<a id="sym-148422"></a>

## UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 167 · function

```
UE::ConcertSyncTests::Replication::Stream::FRejectChangeStreamWithConflictingAuthority::RunTest::__anon9b63d8620502(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 167–182

```
166 Захват лямбды — [this, TestObject, TheSenderStreamID = SenderStreamID, &TestObjectInReceiverStreamId, &bReceivedResponseAddingFloat]
168 Записывает в bReceivedResponseAddingFloat значение true
169 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
170 Вызывает TestEqual(TEXT("Append Float > 1 conflict"), Response.AuthorityConflicts.Num(), 1)
171 Если (const FConcertReplicatedObjectId* ConflictingObject = Response.AuthorityConflicts.Find(TestObjectInReceiverStreamId))
173   Вызывает TestEqual(TEXT("Append float > Conflict > Sender Stream correct"), ConflictingObject->StreamId, TheSenderStreamID)
174   Вызывает TestEqual(TEXT("Append float > Conflict > Object correct"), ConflictingObject->Object, FSoftObjectPath(TestObject))
175   Вызывает TestEqual(TEXT("Append float > Conflict > Endpoint ID correct"), ConflictingObject->SenderEndpointId, Client_Sender->ClientSessionMock->GetSessionClientEndpointId())
177 Иначе
179   Вызывает AddError(TEXT("Expected to find an authority object conflict for TestObject"))
181 Вызывает TestTrue(TEXT("Append Float > Failure"), Response.IsFailure())
```

<a id="sym-148423"></a>

## UE::ConcertSyncTests::Replication::Stream::FChangeStreamIsAtmoic::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 190 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FChangeStreamIsAtmoic::RunTest(const FString & Parameters)
```

AST · строки 190–227

```
192 Объявляет — using namespace ConcertSyncClient::Replication;
195 Объявляет — UTestReflectionObject* TestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
196 Вызывает SetUpClientAndServer()
199 Объявляет — auto[StreamId, Stream] = CreateFloatPropertyStream(*TestObject);
200 Объявляет — FConcertReplication_ChangeStream_Request CreateStreamRequest;
201 Вызывает CreateStreamRequest.StreamsToAdd.Add(Stream)
202 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("CreateStreamRequest"), CreateStreamRequest, { Stream.BaseDescription })
205 Объявляет — FConcertReplication_ChangeStream_Request InvalidRequest;
206 Объявляет — FConcertPropertySelection NewSelection = GetPropertySelection(Stream, *TestObject);
207 Вызывает AddFloatProperty(NewSelection)
208 Вызывает InvalidRequest.ObjectsToPut.Add(FConcertObjectInStreamID{ StreamId, TestObject}, FConcertReplication_ChangeStream_PutObject{ NewSelection })
209 Вызывает InvalidRequest.StreamsToAdd.Add(Stream)
212 Вызывает AddExpectedError(TEXT("Rejecting ChangeStream"))
214 Объявляет — bool bReceivedChangeStreamResponse = false;
215 Вызывает ClientReplicationManager_Sender->ChangeStream(InvalidRequest) .Next([this, &bReceivedChangeStreamResponse](FConcertReplication_ChangeStream_Response&& Response) { bReceivedChangeStreamResponse = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestTrue(TEXT("Invalid Request > Modify Stream > Failure"), Response.IsFailure()); })
223 Вызывает TestTrue(TEXT("Invalid Request > Modify Stream > Received response"), bReceivedChangeStreamResponse)
224 Вызывает ValidateSenderClientStreams(TEXT("Invalid Request"), { Stream.BaseDescription })
226 Возвращает true
```

<a id="sym-148424"></a>

## UE::ConcertSyncTests::Replication::Stream::FChangeStreamIsAtmoic::RunTest::__anon9b63d8620602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 217 · function

```
UE::ConcertSyncTests::Replication::Stream::FChangeStreamIsAtmoic::RunTest::__anon9b63d8620602(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 217–221

```
216 Захват лямбды — [this, &bReceivedChangeStreamResponse]
218 Записывает в bReceivedChangeStreamResponse значение true
219 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
220 Вызывает TestTrue(TEXT("Invalid Request > Modify Stream > Failure"), Response.IsFailure())
```

<a id="sym-148425"></a>

## UE::ConcertSyncTests::Replication::Stream::FRemovingObjectClearsAuthority::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 231 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FRemovingObjectClearsAuthority::RunTest(const FString & Parameters)
```

AST · строки 231–265

```
233 Объявляет — using namespace ConcertSyncClient::Replication;
236 Объявляет — UTestReflectionObject* TestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
237 Объявляет — auto[SenderStreamId, SenderStream] = CreateFloatPropertyStream(*TestObject);
238 Объявляет — auto[ReceiverStreamId, ReceiverStream] = CreateFloatPropertyStream(*TestObject);
239 Записывает в SenderArgs.Streams значение { SenderStream }
240 Записывает в ReceiverArgs.Streams значение { ReceiverStream }
241 Вызывает SetUpClientAndServer()
244 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestTrue(TEXT("Sender > Success taking authority"), Response.RejectedObjects.IsEmpty()); })
252 Объявляет — FConcertReplication_ChangeStream_Request RemoveObjectRequest;
253 Вызывает RemoveObjectRequest.ObjectsToRemove.Add({ SenderStreamId, TestObject })
254 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Remove Object"), RemoveObjectRequest, {})
257 Вызывает ClientReplicationManager_Receiver->TakeAuthorityOver({ TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestTrue(TEXT("Receiver > Success taking authority"), Response.RejectedObjects.IsEmpty()); })
264 Возвращает true
```

<a id="sym-148426"></a>

## UE::ConcertSyncTests::Replication::Stream::FRemovingObjectClearsAuthority::RunTest::__anon9b63d8620702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 246 · function

```
UE::ConcertSyncTests::Replication::Stream::FRemovingObjectClearsAuthority::RunTest::__anon9b63d8620702(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 246–249

```
245 Захват лямбды — [this]
247 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
248 Вызывает TestTrue(TEXT("Sender > Success taking authority"), Response.RejectedObjects.IsEmpty())
```

<a id="sym-148427"></a>

## UE::ConcertSyncTests::Replication::Stream::FRemovingObjectClearsAuthority::RunTest::__anon9b63d8620802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 259 · function

```
UE::ConcertSyncTests::Replication::Stream::FRemovingObjectClearsAuthority::RunTest::__anon9b63d8620802(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [this]
260 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
261 Вызывает TestTrue(TEXT("Receiver > Success taking authority"), Response.RejectedObjects.IsEmpty())
```

<a id="sym-148428"></a>

## UE::ConcertSyncTests::Replication::Stream::FChangingStreamTimeoutRetainsServerState::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Change.cpp, строка 271 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FChangingStreamTimeoutRetainsServerState::RunTest(const FString & Parameters)
```

AST · строки 271–296

```
274 Объявляет — UTestReflectionObject* TestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
275 Объявляет — auto[InitialStreamId, InitialStream] = CreateFloatPropertyStream(*TestObject);
276 Записывает в SenderArgs.Streams значение { InitialStream }
277 Вызывает SetUpClientAndServer()
278 Вызывает ServerSession->SetTestFlags(EServerSessionTestingFlags::AllowRequestTimeouts)
281 Вызывает ServerSession->UnregisterCustomRequestHandler<FConcertReplication_ChangeStream_Request>()
282 Объявляет — FConcertReplication_ChangeStream_Request Request;
283 Вызывает Request.ObjectsToRemove.Add({ InitialStreamId, TestObject })
284 Вызывает ClientReplicationManager_Sender->ChangeStream(Request)
287 Объявляет — TArray<FConcertReplicationStream> Streams = ClientReplicationManager_Sender->GetRegisteredStreams();
288 Если (Streams.IsEmpty())
290   Вызывает AddError(TEXT("Stream change was not reverted"))
291   Возвращает true
293 Вызывает TestTrue(TEXT("Timed out Stream change reverted"), Streams[0].BaseDescription.ReplicationMap.ReplicatedObjects.Contains(TestObject))
295 Возвращает true
```

<a id="sym-148429"></a>

## UE::ConcertSyncTests::Replication::Stream::FChangeFrequency::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 26 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FChangeFrequency::RunTest(const FString & Parameters)
```

AST · строки 26–119

```
29 Объявляет — UTestReflectionObject* MainTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
30 Объявляет — UTestReflectionObject* SecondaryTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
31 Объявляет — FGuid FloatStreamId;
32 Объявляет — FConcertReplicationStream FloatStream;
33 Записывает в Tie(FloatStreamId, FloatStream) значение CreateFloatPropertyStream(*MainTestObject)
34 Записывает в SenderArgs.Streams значение { FloatStream }
36 Вызывает SetUpClientAndServer()
38 Вызывает AddExpectedError(TEXT("Rejecting ChangeStream"), EAutomationExpectedErrorFlags::Contains, 2)
40 Объявляет — FConcertBaseStreamInfo ExpectedStream = FloatStream.BaseDescription;
44 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
45 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange { .NewDefaults = { EConcertObjectReplicationMode::SpecifiedRate, 42 }, .Flags = EConcertReplicationChangeFrequencyFlags::SetDefaults };
46 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
48 Записывает в ExpectedStream.FrequencySettings.Defaults значение { EConcertObjectReplicationMode::SpecifiedRate, 42 }
49 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("SpecifiedRate with 42"), ChangeRequest, { ExpectedStream })
54 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
55 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange { .NewDefaults = { EConcertObjectReplicationMode::SpecifiedRate, 1 } };
56 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
57 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Do not update defaults without update flags"), ChangeRequest, { ExpectedStream })
61 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
62 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange { .NewDefaults = { EConcertObjectReplicationMode::SpecifiedRate, 0 }, .Flags = EConcertReplicationChangeFrequencyFlags::SetDefaults };
63 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
64 Вызывает ChangeStreamForSenderClientAndValidate( TEXT("Defaults > Rate 0"), ChangeRequest, { ExpectedStream }, EChangeStreamValidation::TestWasHandled | EChangeStreamValidation::TestResponseFailed ) .Next([this, FloatStreamId](FConcertReplication_ChangeStream_Response&& Response) { const EConcertChangeStreamFrequencyErrorCode* ErrorCode = Response.FrequencyErrors.DefaultFailures.Find(FloatStreamId); TestTrue(TEXT("Defaults > Rate 0 > Rejection code"), ErrorCode && *ErrorCode == EConcertChangeStreamFrequencyErrorCode::InvalidReplicationRate); })
79 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
81 Объявляет — FConcertReplication_ChangeStream_PutObject PutObject;
82 Вызывает AddFloatProperty(PutObject.Properties)
83 Записывает в PutObject.ClassPath значение SecondaryTestObject->GetClass()
84 Вызывает ChangeRequest.ObjectsToPut.Add({ FloatStreamId, SecondaryTestObject }, PutObject)
86 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
87 Вызывает FrequencyChange.OverridesToAdd.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 0 })
88 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
90 Вызывает ChangeStreamForSenderClientAndValidate( TEXT("Failing frequency update reverts other changes in request (atomicity)"), ChangeRequest, { ExpectedStream }, EChangeStreamValidation::TestWasHandled | EChangeStreamValidation::TestResponseFailed )
100 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
102 Объявляет — FConcertReplication_ChangeStream_PutObject PutObject;
103 Вызывает AddFloatProperty(PutObject.Properties)
104 Записывает в PutObject.ClassPath значение SecondaryTestObject->GetClass()
105 Вызывает ChangeRequest.ObjectsToPut.Add({ FloatStreamId, SecondaryTestObject }, PutObject)
107 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
108 Вызывает FrequencyChange.OverridesToAdd.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 101 })
109 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
111 Объявляет — FConcertReplicatedObjectInfo& ExpectedSecondary = ExpectedStream.ReplicationMap.ReplicatedObjects.Add(SecondaryTestObject);
112 Вызывает AddFloatProperty(ExpectedSecondary.PropertySelection)
113 Записывает в ExpectedSecondary.ClassPath значение SecondaryTestObject->GetClass()
114 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 101 })
115 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Register object and set frequency"), ChangeRequest, { ExpectedStream })
118 Возвращает true
```

<a id="sym-148430"></a>

## UE::ConcertSyncTests::Replication::Stream::FChangeFrequency::RunTest::__anon12399dae0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 71 · function

```
UE::ConcertSyncTests::Replication::Stream::FChangeFrequency::RunTest::__anon12399dae0102(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this, FloatStreamId]
72 Объявляет — const EConcertChangeStreamFrequencyErrorCode* ErrorCode = Response.FrequencyErrors.DefaultFailures.Find(FloatStreamId);
73 Вызывает TestTrue(TEXT("Defaults > Rate 0 > Rejection code"), ErrorCode && *ErrorCode == EConcertChangeStreamFrequencyErrorCode::InvalidReplicationRate)
```

<a id="sym-148431"></a>

## UE::ConcertSyncTests::Replication::Stream::FPutAddAndRemoveFrequencyFlow::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 127 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FPutAddAndRemoveFrequencyFlow::RunTest(const FString & Parameters)
```

AST · строки 127–168

```
129 Объявляет — UTestReflectionObject* MainTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
130 Объявляет — UTestReflectionObject* SecondaryTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
131 Объявляет — auto[FloatStreamId, FloatStream] = CreateFloatPropertyStream(*MainTestObject);
132 Записывает в SenderArgs.Streams значение { FloatStream }
133 Вызывает SetUpClientAndServer()
135 Объявляет — FConcertBaseStreamInfo ExpectedStream = FloatStream.BaseDescription;
138 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
139 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
140 Вызывает FrequencyChange.OverridesToPut.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 21 })
141 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
143 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 21 })
144 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Put SpecifiedRate 21"), ChangeRequest, { ExpectedStream })
148 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
149 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
150 Вызывает FrequencyChange.OverridesToAdd.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 22 })
151 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
153 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 22 })
154 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Add SpecifiedRate 22"), ChangeRequest, { ExpectedStream })
158 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
159 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
160 Вызывает FrequencyChange.OverridesToRemove.Add(MainTestObject)
161 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
163 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Remove(MainTestObject)
164 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Remove"), ChangeRequest, { ExpectedStream })
167 Возвращает true
```

<a id="sym-148432"></a>

## UE::ConcertSyncTests::Replication::Stream::FRemovingObjectRemovesFrequencyEntry::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 176 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FRemovingObjectRemovesFrequencyEntry::RunTest(const FString & Parameters)
```

AST · строки 176–222

```
179 Объявляет — UTestReflectionObject* MainTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
180 Объявляет — UTestReflectionObject* SecondaryTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
181 Объявляет — auto[FloatStreamId, FloatStream] = CreateFloatPropertyStream(*MainTestObject);
182 Записывает в SenderArgs.Streams значение { FloatStream }
184 Вызывает SetUpClientAndServer()
185 Объявляет — FConcertBaseStreamInfo ExpectedStream = FloatStream.BaseDescription;
189 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
191 Объявляет — FConcertReplication_ChangeStream_PutObject PutObject;
192 Вызывает AddFloatProperty(PutObject.Properties)
193 Записывает в PutObject.ClassPath значение SecondaryTestObject->GetClass()
194 Вызывает ChangeRequest.ObjectsToPut.Add({ FloatStreamId, SecondaryTestObject }, PutObject)
196 Вызывает ExpectedStream.ReplicationMap.ReplicatedObjects.Add(SecondaryTestObject, FConcertReplicatedObjectInfo{ PutObject.ClassPath, PutObject.Properties })
197 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Add MainTestObject & SecondaryObject"), ChangeRequest, { ExpectedStream })
201 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
202 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
203 Вызывает FrequencyChange.OverridesToPut.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 21 })
204 Вызывает FrequencyChange.OverridesToPut.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 22 })
205 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
207 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 21 })
208 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 22 })
209 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Put SpecifiedRate 21 & 22"), ChangeRequest, { ExpectedStream })
213 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
214 Вызывает ChangeRequest.ObjectsToRemove.Add({ FloatStreamId, MainTestObject })
216 Вызывает ExpectedStream.ReplicationMap.ReplicatedObjects.Remove(MainTestObject)
217 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Remove(MainTestObject)
218 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Unregister object > removes frequency entry"), ChangeRequest, { ExpectedStream })
221 Возвращает true
```

<a id="sym-148433"></a>

## UE::ConcertSyncTests::Replication::Stream::FPutReplacesAll::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 230 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FPutReplacesAll::RunTest(const FString & Parameters)
```

AST · строки 230–280

```
233 Объявляет — UTestReflectionObject* MainTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
234 Объявляет — UTestReflectionObject* SecondaryTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
235 Объявляет — auto[FloatStreamId, FloatStream] = CreateFloatPropertyStream(*MainTestObject);
236 Записывает в SenderArgs.Streams значение { FloatStream }
237 Вызывает SetUpClientAndServer()
239 Объявляет — FConcertBaseStreamInfo ExpectedStream = FloatStream.BaseDescription;
242 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
244 Объявляет — FConcertReplication_ChangeStream_PutObject PutObject;
245 Вызывает AddFloatProperty(PutObject.Properties)
246 Записывает в PutObject.ClassPath значение SecondaryTestObject->GetClass()
247 Вызывает ChangeRequest.ObjectsToPut.Add({ FloatStreamId, SecondaryTestObject }, PutObject)
249 Вызывает ExpectedStream.ReplicationMap.ReplicatedObjects.Add(SecondaryTestObject, FConcertReplicatedObjectInfo{ PutObject.ClassPath, PutObject.Properties })
250 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Add MainTestObject & SecondaryObject"), ChangeRequest, { ExpectedStream })
256 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
257 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
258 Вызывает FrequencyChange.OverridesToPut.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 10 })
259 Вызывает FrequencyChange.OverridesToPut.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 20 })
260 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
262 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 10 })
263 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 20 })
264 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Add MainTestObject & SecondaryObject"), ChangeRequest, { ExpectedStream })
269 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
270 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
271 Вызывает FrequencyChange.OverridesToPut.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 100 })
272 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
274 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 100 })
275 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Remove(SecondaryTestObject)
276 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Put replaces all overrides"), ChangeRequest, { ExpectedStream })
279 Возвращает true
```

<a id="sym-148434"></a>

## UE::ConcertSyncTests::Replication::Stream::FAddAfterPut::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 288 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FAddAfterPut::RunTest(const FString & Parameters)
```

AST · строки 288–310

```
291 Объявляет — UTestReflectionObject* MainTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
292 Объявляет — auto[FloatStreamId, FloatStream] = CreateFloatPropertyStream(*MainTestObject);
293 Записывает в SenderArgs.Streams значение { FloatStream }
294 Вызывает SetUpClientAndServer()
296 Объявляет — FConcertBaseStreamInfo ExpectedStream = FloatStream.BaseDescription;
299 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
300 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
301 Вызывает FrequencyChange.OverridesToPut.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 25 })
302 Вызывает FrequencyChange.OverridesToAdd.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 50 })
303 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
305 Вызывает ExpectedStream.FrequencySettings.ObjectOverrides.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 50 })
306 Вызывает ChangeStreamForSenderClientAndValidate(TEXT("Put SpecifiedRate 25, then add 50"), ChangeRequest, { ExpectedStream })
309 Возвращает true
```

<a id="sym-148435"></a>

## UE::ConcertSyncTests::Replication::Stream::FCannotChangeFrequencyOfUnregistered::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 318 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FCannotChangeFrequencyOfUnregistered::RunTest(const FString & Parameters)
```

AST · строки 318–380

```
321 Объявляет — UTestReflectionObject* MainTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
322 Объявляет — UTestReflectionObject* SecondaryTestObject = NewObject<UTestReflectionObject>(GetTransientPackage());
323 Объявляет — FGuid FloatStreamId;
324 Объявляет — FConcertReplicationStream FloatStream;
325 Записывает в Tie(FloatStreamId, FloatStream) значение CreateFloatPropertyStream(*MainTestObject)
326 Записывает в SenderArgs.Streams значение { FloatStream }
328 Вызывает SetUpClientAndServer()
330 Вызывает AddExpectedError(TEXT("Rejecting ChangeStream"),EAutomationExpectedErrorFlags::Contains, 2)
333 Объявляет — FConcertBaseStreamInfo ExpectedStream = FloatStream.BaseDescription;
337 Объявляет — const FGuid UnregisteredStreamId = FGuid::NewGuid();
339 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
340 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
341 Вызывает FrequencyChange.OverridesToPut.Add(MainTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 50 })
342 Вызывает ChangeRequest.FrequencyChanges.Add(UnregisteredStreamId, FrequencyChange)
344 Вызывает ChangeStreamForSenderClientAndValidate( TEXT("Cannot change frequency of unregistered stream"), ChangeRequest, { ExpectedStream }, EChangeStreamValidation::TestWasHandled | EChangeStreamValidation::TestResponseFailed ) .Next([this, &UnregisteredStreamId, &MainTestObject](FConcertReplication_ChangeStream_Response&& Response) { const EConcertChangeObjectFrequencyErrorCode* ErrorCode = Response.FrequencyErrors.OverrideFailures.Find({ UnregisteredStreamId, MainTestObject }); TestTrue(TEXT("Cannot change frequency of unregistered stream > Rejection code (defaults)"), Response.FrequencyErrors.DefaultFailures.IsEmpty()); TestTrue(TEXT("Cannot change frequency of unregistered stream > Rejection code (object)"), ErrorCode && *ErrorCode == EConcertChangeObjectFrequencyErrorCode::NotRegistered); })
360 Объявляет — FConcertReplication_ChangeStream_Request ChangeRequest;
361 Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
362 Вызывает FrequencyChange.OverridesToPut.Add(SecondaryTestObject, { EConcertObjectReplicationMode::SpecifiedRate, 100 })
363 Вызывает ChangeRequest.FrequencyChanges.Add(FloatStreamId, FrequencyChange)
365 Вызывает ChangeStreamForSenderClientAndValidate( TEXT("Cannot add non-registered object"), ChangeRequest, { ExpectedStream }, EChangeStreamValidation::TestWasHandled | EChangeStreamValidation::TestResponseFailed ) .Next([this, FloatStreamId, SecondaryTestObject](FConcertReplication_ChangeStream_Response&& Response) { const EConcertChangeObjectFrequencyErrorCode* ErrorCode = Response.FrequencyErrors.OverrideFailures.Find({ FloatStreamId, SecondaryTestObject }); TestTrue(TEXT("Cannot add non-registered object > Rejection code (defaults)"), Response.FrequencyErrors.DefaultFailures.IsEmpty()); TestTrue(TEXT("Cannot add non-registered object > Rejection code (object)"), ErrorCode && *ErrorCode == EConcertChangeObjectFrequencyErrorCode::NotRegistered); })
379 Возвращает true
```

<a id="sym-148436"></a>

## UE::ConcertSyncTests::Replication::Stream::FCannotChangeFrequencyOfUnregistered::RunTest::__anon12399dae0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 351 · function

```
UE::ConcertSyncTests::Replication::Stream::FCannotChangeFrequencyOfUnregistered::RunTest::__anon12399dae0202(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 351–355

```
350 Захват лямбды — [this, &UnregisteredStreamId, &MainTestObject]
352 Объявляет — const EConcertChangeObjectFrequencyErrorCode* ErrorCode = Response.FrequencyErrors.OverrideFailures.Find({ UnregisteredStreamId, MainTestObject });
353 Вызывает TestTrue(TEXT("Cannot change frequency of unregistered stream > Rejection code (defaults)"), Response.FrequencyErrors.DefaultFailures.IsEmpty())
354 Вызывает TestTrue(TEXT("Cannot change frequency of unregistered stream > Rejection code (object)"), ErrorCode && *ErrorCode == EConcertChangeObjectFrequencyErrorCode::NotRegistered)
```

<a id="sym-148437"></a>

## UE::ConcertSyncTests::Replication::Stream::FCannotChangeFrequencyOfUnregistered::RunTest::__anon12399dae0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Frequency.cpp, строка 372 · function

```
UE::ConcertSyncTests::Replication::Stream::FCannotChangeFrequencyOfUnregistered::RunTest::__anon12399dae0302(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 372–376

```
371 Захват лямбды — [this, FloatStreamId, SecondaryTestObject]
373 Объявляет — const EConcertChangeObjectFrequencyErrorCode* ErrorCode = Response.FrequencyErrors.OverrideFailures.Find({ FloatStreamId, SecondaryTestObject });
374 Вызывает TestTrue(TEXT("Cannot add non-registered object > Rejection code (defaults)"), Response.FrequencyErrors.DefaultFailures.IsEmpty())
375 Вызывает TestTrue(TEXT("Cannot add non-registered object > Rejection code (object)"), ErrorCode && *ErrorCode == EConcertChangeObjectFrequencyErrorCode::NotRegistered)
```

<a id="sym-148438"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 26 · function

```
bool UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest(const FString & Parameters)
```

AST · строки 26–197

```
29 Вызывает SetUpClientAndServer()
31 Объявляет — const FGuid SenderEndpointId = Client_Sender->ClientSessionMock->GetSessionClientEndpointId();
32 Объявляет — const FSoftObjectPath TestObjectPath{ TestObject };
33 Объявляет — FConcertReplication_QueryReplicationInfo_Request Request;
34 Записывает в Request.ClientEndpointIds значение { SenderEndpointId }
35 Объявляет — auto TestReplicationMapContent = [this, &SenderEndpointId](const FConcertReplication_QueryReplicationInfo_Response& Response) { TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId); if (!Info) { AddError(TEXT("No info about sending client!")); return; } TestEqual(TEXT("Only received info about requested client"), Response.ClientInfo.Num(), 1); TestEqual(TEXT("Exactly one stream data"), Info->Streams.Num(), 1); if (Info->Streams.IsEmpty()) { return; } const FConcertBaseStreamInfo& StreamDescription = Info->Streams[0]; TestEqual(TEXT("StreamDescription->Identifier correct"), StreamDescription.Identifier, SenderStreamId); TestEqual(TEXT("StreamDescription->ReplicationMap has exactly 1 object"), StreamDescription.ReplicationMap.ReplicatedObjects.Num(), 1); const FConcertObjectReplicationMap ExpectedReplicationMap = CreateSenderArgs().Streams[0].BaseDescription.ReplicationMap; TestEqual(TEXT("Registered and reported replication maps match"), StreamDescription.ReplicationMap, ExpectedReplicationMap); };
62 Объявляет — bool bReceivedFirstQueryResponse = false;
63 Вызывает ClientReplicationManager_Receiver->QueryClientInfo(Request) .Next([this, &SenderEndpointId, &TestReplicationMapContent, &bReceivedFirstQueryResponse](FConcertReplication_QueryReplicationInfo_Response&& Response) mutable { bReceivedFirstQueryResponse = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestReplicationMapContent(Response); if (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId)) { TestEqual(TEXT("Contains no authority data"), Info->Authority.Num(), 0); } })
75 Вызывает TestTrue(TEXT("Received query response (before taking authority)"), bReceivedFirstQueryResponse)
78 Объявляет — bool bSenderReceivedResponse = false;
79 Вызывает ClientReplicationManager_Sender->TakeAuthorityOver({ TestObjectPath }) .Next([this, &bSenderReceivedResponse](const FConcertReplication_ChangeAuthority_Response& Response) mutable { bSenderReceivedResponse = true; TestEqual(TEXT("No rejection taking authority"), Response.RejectedObjects.Num(), 0); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); })
86 Вызывает TestTrue(TEXT("Received response taking authority"), bSenderReceivedResponse)
88 Объявляет — bool bReceivedSecondQueryResponse = false;
89 Вызывает ClientReplicationManager_Receiver->QueryClientInfo(Request) .Next([this, &SenderEndpointId, &TestReplicationMapContent, &TestObjectPath, &bReceivedSecondQueryResponse](FConcertReplication_QueryReplicationInfo_Response&& Response) mutable { bReceivedSecondQueryResponse = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); TestReplicationMapContent(Response); const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId); if (!Info || Info->Authority.IsEmpty()) { AddError(TEXT("Missing authority data")); return; } TestEqual(TEXT("Exactly 1 authority stream"), Info->Authority.Num(), 1); const FConcertAuthorityClientInfo& AuthorityInfo = Info->Authority[0]; TestEqual(TEXT("Authority stream ID matches registered stream ID"), AuthorityInfo.StreamId, SenderStreamId); TestEqual(TEXT("Has authority over exactly 1 object"), AuthorityInfo.AuthoredObjects.Num(), 1); TestTrue(TEXT("Has authority over registered object"), AuthorityInfo.AuthoredObjects.Contains(TestObjectPath)); })
109 Вызывает TestTrue(TEXT("Received response to taking authority"), bSenderReceivedResponse)
110 Вызывает TestTrue(TEXT("Received query response (after taking authority)"), bReceivedSecondQueryResponse)
113 Объявляет — bool bReceivedResponse_SkipStreamInfo = false;
114 Записывает в Request.QueryFlags значение EConcertQueryClientStreamFlags::SkipStreamInfo
115 Вызывает ClientReplicationManager_Receiver->QueryClientInfo(Request) .Next([this, &SenderEndpointId, &bReceivedResponse_SkipStreamInfo](FConcertReplication_QueryReplicationInfo_Response&& Response) mutable { bReceivedResponse_SkipStreamInfo = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); if (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId)) { TestEqual(TEXT("SkipStreamInfo > No stream data"), Info->Streams.Num(), 0); } })
125 Вызывает TestTrue(TEXT("bReceivedResponse_SkipStreamInfo"), bReceivedResponse_SkipStreamInfo)
128 Объявляет — bool bReceivedResponse_SkipProperties = false;
129 Записывает в Request.QueryFlags значение EConcertQueryClientStreamFlags::SkipProperties
130 Вызывает ClientReplicationManager_Receiver->QueryClientInfo(Request) .Next([this, &SenderEndpointId, &TestObjectPath, &bReceivedResponse_SkipProperties](FConcertReplication_QueryReplicationInfo_Response&& Response) mutable { bReceivedResponse_SkipProperties = true; const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId); TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); if (!Info || Info->Streams.IsEmpty()) { AddError(TEXT("SkipProperties > No stream info")); return; } const FConcertReplicatedObjectInfo* ObjectInfo = Info->Streams[0].ReplicationMap.ReplicatedObjects.Find(TestObjectPath); if (!ObjectInfo) { AddError(TEXT("SkipProperties > No object info")); return; } TestEqual(TEXT("SkipProperties > No property data"), ObjectInfo->PropertySelection.ReplicatedProperties.Num(), 0); })
150 Вызывает TestTrue(TEXT("bReceivedResponse_SkipProperties"), bReceivedResponse_SkipProperties)
153 Объявляет — bool bReceivedResponse_SkipAuthority = false;
154 Записывает в Request.QueryFlags значение EConcertQueryClientStreamFlags::SkipAuthority
155 Вызывает ClientReplicationManager_Receiver->QueryClientInfo(Request) .Next([this, &SenderEndpointId, &bReceivedResponse_SkipAuthority](FConcertReplication_QueryReplicationInfo_Response&& Response) mutable { bReceivedResponse_SkipAuthority = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); if (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId)) { TestEqual(TEXT("SkipAuthority > No authority data"), Info->Authority.Num(), 0); } })
165 Вызывает TestTrue(TEXT("bReceivedResponse_SkipAuthority"), bReceivedResponse_SkipAuthority)
168 Объявляет — FConcertReplication_ChangeStream_Request AddFrequencyInfo;
169 Объявляет — FConcertReplication_ChangeStream_Frequency& FrequencyChange = AddFrequencyInfo.FrequencyChanges.Add(SenderStreamId);
170 Записывает в FrequencyChange.OverridesToPut.Add(TestObjectPath) значение { EConcertObjectReplicationMode::SpecifiedRate, 20 }
171 Записывает в FrequencyChange.NewDefaults значение { EConcertObjectReplicationMode::SpecifiedRate, 42 }
172 Записывает в FrequencyChange.Flags значение EConcertReplicationChangeFrequencyFlags::SetDefaults
174 Вызывает ClientReplicationManager_Sender->ChangeStream(AddFrequencyInfo) .Next([this](FConcertReplication_ChangeStream_Response&& Response) { TestTrue(TEXT("Changed frequency"), Response.IsSuccess()); })
180 Объявляет — bool bReceivedResponse_SkipFrequency = false;
181 Записывает в Request.QueryFlags значение EConcertQueryClientStreamFlags::SkipFrequency
182 Вызывает ClientReplicationManager_Receiver->QueryClientInfo(Request) .Next([this, &SenderEndpointId, &bReceivedResponse_SkipFrequency](FConcertReplication_QueryReplicationInfo_Response&& Response) mutable { bReceivedResponse_SkipFrequency = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); if (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId) ; Info && ensureAlways(Info->Streams.Num() == 1)) { const FConcertStreamFrequencySettings& FrequencySettings = Info->Streams[0].FrequencySettings; TestEqual(TEXT("SkipFrequency > No frequency override data"), FrequencySettings.ObjectOverrides.Num(), 0); } })
194 Вызывает TestTrue(TEXT("bReceivedResponse_SkipFrequency"), bReceivedResponse_SkipFrequency)
196 Возвращает true
```

<a id="sym-148439"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 36 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120102(const FConcertReplication_QueryReplicationInfo_Response& Response)
```

Лямбда AST · строки 36–59

```
35 Захват лямбды — [this, &SenderEndpointId]
37 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
39 Объявляет — const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId);
40 Если (!Info)
42   Вызывает AddError(TEXT("No info about sending client!"))
43   Завершает вызов без значения
46 Вызывает TestEqual(TEXT("Only received info about requested client"), Response.ClientInfo.Num(), 1)
47 Вызывает TestEqual(TEXT("Exactly one stream data"), Info->Streams.Num(), 1)
48 Если (Info->Streams.IsEmpty())
50   Завершает вызов без значения
53 Объявляет — const FConcertBaseStreamInfo& StreamDescription = Info->Streams[0];
54 Вызывает TestEqual(TEXT("StreamDescription->Identifier correct"), StreamDescription.Identifier, SenderStreamId)
55 Вызывает TestEqual(TEXT("StreamDescription->ReplicationMap has exactly 1 object"), StreamDescription.ReplicationMap.ReplicatedObjects.Num(), 1)
57 Объявляет — const FConcertObjectReplicationMap ExpectedReplicationMap = CreateSenderArgs().Streams[0].BaseDescription.ReplicationMap;
58 Вызывает TestEqual(TEXT("Registered and reported replication maps match"), StreamDescription.ReplicationMap, ExpectedReplicationMap)
```

<a id="sym-148440"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 65 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120202(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 65–74

```
64 Захват лямбды — [this, &SenderEndpointId, &TestReplicationMapContent, &bReceivedFirstQueryResponse]
66 Записывает в bReceivedFirstQueryResponse значение true
67 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
69 Вызывает TestReplicationMapContent(Response)
70 Если (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId))
72   Вызывает TestEqual(TEXT("Contains no authority data"), Info->Authority.Num(), 0)
```

<a id="sym-148441"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 81 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120302(const FConcertReplication_ChangeAuthority_Response& Response)
```

Лямбда AST · строки 81–85

```
80 Захват лямбды — [this, &bSenderReceivedResponse]
82 Записывает в bSenderReceivedResponse значение true
83 Вызывает TestEqual(TEXT("No rejection taking authority"), Response.RejectedObjects.Num(), 0)
84 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
```

<a id="sym-148442"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 91 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120402(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 91–108

```
90 Захват лямбды — [this, &SenderEndpointId, &TestReplicationMapContent, &TestObjectPath, &bReceivedSecondQueryResponse]
92 Записывает в bReceivedSecondQueryResponse значение true
93 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
94 Вызывает TestReplicationMapContent(Response)
96 Объявляет — const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId);
97 Если (!Info || Info->Authority.IsEmpty())
99   Вызывает AddError(TEXT("Missing authority data"))
100   Завершает вызов без значения
103 Вызывает TestEqual(TEXT("Exactly 1 authority stream"), Info->Authority.Num(), 1)
104 Объявляет — const FConcertAuthorityClientInfo& AuthorityInfo = Info->Authority[0];
105 Вызывает TestEqual(TEXT("Authority stream ID matches registered stream ID"), AuthorityInfo.StreamId, SenderStreamId)
106 Вызывает TestEqual(TEXT("Has authority over exactly 1 object"), AuthorityInfo.AuthoredObjects.Num(), 1)
107 Вызывает TestTrue(TEXT("Has authority over registered object"), AuthorityInfo.AuthoredObjects.Contains(TestObjectPath))
```

<a id="sym-148443"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 117 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120502(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 117–124

```
116 Захват лямбды — [this, &SenderEndpointId, &bReceivedResponse_SkipStreamInfo]
118 Записывает в bReceivedResponse_SkipStreamInfo значение true
119 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
120 Если (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId))
122   Вызывает TestEqual(TEXT("SkipStreamInfo > No stream data"), Info->Streams.Num(), 0)
```

<a id="sym-148444"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 132 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120602(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 132–149

```
131 Захват лямбды — [this, &SenderEndpointId, &TestObjectPath, &bReceivedResponse_SkipProperties]
133 Записывает в bReceivedResponse_SkipProperties значение true
134 Объявляет — const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId);
135 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
136 Если (!Info || Info->Streams.IsEmpty())
138   Вызывает AddError(TEXT("SkipProperties > No stream info"))
139   Завершает вызов без значения
142 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Info->Streams[0].ReplicationMap.ReplicatedObjects.Find(TestObjectPath);
143 Если (!ObjectInfo)
145   Вызывает AddError(TEXT("SkipProperties > No object info"))
146   Завершает вызов без значения
148 Вызывает TestEqual(TEXT("SkipProperties > No property data"), ObjectInfo->PropertySelection.ReplicatedProperties.Num(), 0)
```

<a id="sym-148445"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 157 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120702(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 157–164

```
156 Захват лямбды — [this, &SenderEndpointId, &bReceivedResponse_SkipAuthority]
158 Записывает в bReceivedResponse_SkipAuthority значение true
159 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
160 Если (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId))
162   Вызывает TestEqual(TEXT("SkipAuthority > No authority data"), Info->Authority.Num(), 0)
```

<a id="sym-148446"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 176 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120802(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Вызывает TestTrue(TEXT("Changed frequency"), Response.IsSuccess())
```

<a id="sym-148447"></a>

## UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Stream/StreamRequestTests_Query.cpp, строка 184 · function

```
UE::ConcertSyncTests::Replication::Stream::FQueryOtherClientStreams::RunTest::__anon89fba8120902(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 184–193

```
183 Захват лямбды — [this, &SenderEndpointId, &bReceivedResponse_SkipFrequency]
185 Записывает в bReceivedResponse_SkipFrequency значение true
186 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
187 Если (const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderEndpointId) ; Info && ensureAlways(Info->Streams.Num() == 1))
190   Объявляет — const FConcertStreamFrequencySettings& FrequencySettings = Info->Streams[0].FrequencySettings;
191   Вызывает TestEqual(TEXT("SkipFrequency > No frequency override data"), FrequencySettings.ObjectOverrides.Num(), 0)
```

<a id="sym-148448"></a>

## UE::ConcertSyncTests::Replication::UI::MakeSenderToReceiverContext

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 22 · function

```
FObjectReplicationContext UE::ConcertSyncTests::Replication::UI::MakeSenderToReceiverContext() const
```

AST · строки 22–22

```
22 Возвращает { *Sender, *Server, *Receiver }
```

<a id="sym-148449"></a>

## UE::ConcertSyncTests::Replication::UI::MakeSenderToReceiverContext

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 23 · function

```
FObjectReplicationContext UE::ConcertSyncTests::Replication::UI::MakeSenderToReceiverContext(FReplicationClient & OtherReceiver) const
```

AST · строки 23–23

```
23 Возвращает { *Sender, *Server, OtherReceiver }
```

<a id="sym-148450"></a>

## UE::ConcertSyncTests::Replication::UI::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 25 · prototype

```
UE::ConcertSyncTests::Replication::UI::END_DEFINE_SPEC(FReplicationSyncControlSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148451"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 28 · function

```
void UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define()
```

AST · строки 28–325

```
30 Вызывает BeforeEach([this] { Server = MakeShared<FReplicationServer>(*this); Sender = &Server->ConnectClient(); Receiver = &Server->ConnectClient(); ObjectReplicator = MakeShared<FObjectTestReplicator>(); Sender->JoinReplication(ObjectReplicator->CreateSenderArgs(SenderStreamId)); // Tells client that the object is ready to replicate Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject); // Tells server intent to replicate the object Sender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }); })
44 Вызывает AfterEach([this] { // Test would hold onto this for rest of engine lifetime. Clean up this mini would-be leak. Server.Reset(); ObjectReplicator.Reset(); })
51 Вызывает Describe("Before receiver client joins", [this]() { It("Client will not attempt to replicate", [this]() { ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { AddError(TEXT("Sending client replicated object even though they did not have permission.")); }); ObjectReplicator->TestValuesWereNotReplicated(*this); // This will cause the server to send a sync control event Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereReplicated(*this); }); })
70 Вызывает Describe("When receiver client joins", [this]() { It("Server grants sync control", [this]() { bool bReceivedControlEvent = false; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1); const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Is allowed to replicate"), bMayReplicate && *bMayReplicate); }); // This will cause the server to send a sync control event Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); TestTrue(TEXT("Server sent sync control event"), bReceivedControlEvent); }); })
92 Вызывает Describe("If server revokes sync control", [this]() { It("Client will not attempt to replicate", [this]() { // Like above, this will cause the server to send a sync control event... Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); // ... but we'll just simulate that the server revoked control for any reason
				FConcertReplication_ChangeSyncControl RevokeControl;
				RevokeControl.NewControlStates.Add(FConcertObjectInStreamID{ SenderStreamId, ObjectReplicator->TestObject }, false);
				Server->GetServerSessionMock()->SendCustomEvent(RevokeControl, Sender->GetClientSessionMock()->GetSessionClientEndpointId(), EConcertMessageFlags::ReliableOrdered);
				
				ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId },
					[this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
					{
						AddError(TEXT("Server: Sending client replicated object even though they did not have permission."));
					},
					[this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
					{
						// This error should not fire without the above error (if it does there's a bug in our testing framework) AddError(TEXT("Receiver: Sending client replicated object even though they did not have permission.")); }); ObjectReplicator->TestValuesWereNotReplicated(*this); }); })
118 Вызывает Describe("When receiver client leaves", [this]() { // Joining the 2nd client will cause the server to give the sender client sync control BeforeEach([this]() { Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); }); It("Client will stop replicating", [this]() { // Sanity test that sending works ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereReplicated(*this); Receiver->GetClientReplicationManager().LeaveReplicationSession(); ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); }); It("Server revokes sync control from 1st client", [this]() { bool bReceivedControlEvent = false; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1); const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Is not allowed to replicate"), bMayReplicate && !*bMayReplicate); }); // And now we check that the 2nd sync control event is received. Receiver->GetClientReplicationManager().LeaveReplicationSession(); TestTrue(TEXT("Server sent sync control event"), bReceivedControlEvent); }); })
153 Вызывает Describe("When there are 3 clients",[this]() { It("Sync control is granted only on first join and revoked only on last leave.", [this]() { FReplicationClient& ThirdClient = Server->ConnectClient(); bool bReceivedControlEvent = false; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; }); // 2nd client joining sends the event Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); TestTrue(TEXT("2nd client joining causes sync control to be sent"), bReceivedControlEvent); // 3rd client joining does not send the event because the sender is now sending to clients 2 & 3 bReceivedControlEvent = false; ThirdClient.JoinReplicationAsListener({ ObjectReplicator->TestObject }); TestFalse(TEXT("3rd receiver joining does not cause any sync control to be sent"), bReceivedControlEvent); // 2nd client leaving does not send because the sender is still allowed to send to client 3 bReceivedControlEvent = false; Receiver->GetClientReplicationManager().LeaveReplicationSession(); TestFalse(TEXT("2nd receiver leaving does not cause any sync control to be sent"), bReceivedControlEvent); // 3rd client leaving does cause the event to be sent bReceivedControlEvent = false; ThirdClient.GetClientReplicationManager().LeaveReplicationSession(); TestTrue(TEXT("3rd receiver causes a sync control to be sent"), bReceivedControlEvent); }); It("Replication continues to work when only 1 client leaves", [this]() { FReplicationClient& ThirdClient = Server->ConnectClient(); Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); ThirdClient.JoinReplicationAsListener({ ObjectReplicator->TestObject }); // This should not send any sync control event because the 3rd client is still there (tested in previous case) ... Receiver->GetClientReplicationManager().LeaveReplicationSession(); // ... hence replication still works, too. ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(ThirdClient), { SenderStreamId }); ObjectReplicator->TestValuesWereReplicated(*this); }); })
202 Вызывает Describe("When sender changes authority", [this]() { BeforeEach([this]() { // Joining the 2nd client will cause the server to give the sender client sync control Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); // No events are sent for authority changes, see FConcertReplication_ChangeSyncControl documentation. Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { AddError(TEXT("No sync event was supposed to be sent.")); }); }); It("Client loses sync control when giving up authority explicitly", [this]() { Sender->GetClientReplicationManager().ReleaseAuthorityOf({ ObjectReplicator->TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { // Server did not include the sync loss because the change is implicit (documentation). TestTrue(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.IsEmpty()); }); // This tests that the sender no longer has sync control ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); }); It("Client loses sync control when giving up authority implicitly", [this]() { FConcertReplication_ChangeStream_Request StreamChange; StreamChange.ObjectsToRemove.Add({ SenderStreamId, ObjectReplicator->TestObject }); Sender->GetClientReplicationManager().ChangeStream(StreamChange); // This tests that the sender no longer has sync control ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); }); It("Client gets sync control again when taking back authority", [this]() { Sender->GetClientReplicationManager().ReleaseAuthorityOf({ ObjectReplicator->TestObject }); Sender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { // The server should instantly give sync control because there is another client TestEqual(TEXT("SyncControl.Num() == 1"), Response.SyncControl.NewControlStates.Num(), 1); const FConcertObjectInStreamID ObjectId { SenderStreamId, ObjectReplicator->TestObject }; const bool* bNewState =Response.SyncControl.NewControlStates.Find(ObjectId); TestTrue(TEXT("TestObject is enabled again"), bNewState && *bNewState); }); }); })
259 Вызывает Describe("Local client sync control cache", [this]() { // Joining the 2nd client will cause the server to give the sender client sync control BeforeEach([this]() { Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); // No events are sent for joins nor authority changes, see FConcertReplication_ChangeSyncControl documentation. Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { AddError(TEXT("Server sent sync control event.")); }); }); It("Is correct after join", [this] { IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager(); TestEqual("NumSyncControlledObjects() == 1", Manager.NumSyncControlledObjects(), 1); TestTrue("HasSyncControl()", Manager.HasSyncControl({ SenderStreamId, ObjectReplicator->TestObject })); }); It("Is correct after explicit authority change", [this]() { IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager(); // First release authority over the object and test that the client's local sync control cache updates correctly.
				ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeRelease = Manager.GetSyncControlledObjects();
				FConcertReplication_ChangeAuthority_Request ReleaseAuthority { .ReleaseAuthority = { { ObjectReplicator->TestObject, {{ SenderStreamId }} } } };
				Manager.RequestAuthorityChange(ReleaseAuthority)
					.Next([this, &Manager, &ReleaseAuthority, &SyncControlBeforeRelease](FConcertReplication_ChangeAuthority_Response&& Response)
					{
						// Aggregate is validated in SyncControlState.spec.cpp
						SyncControlBeforeRelease.AppendAuthorityChange(ReleaseAuthority, Response.SyncControl);
						TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects());
					});

				// Now take back authority and test that the client's local sync control cache updates correctly. ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeTake = Manager.GetSyncControlledObjects(); FConcertReplication_ChangeAuthority_Request TakeAuthority { .TakeAuthority = { { ObjectReplicator->TestObject, {{ SenderStreamId }} } } }; Manager.RequestAuthorityChange(ReleaseAuthority) .Next([this, &Manager, &SyncControlBeforeTake, &TakeAuthority](FConcertReplication_ChangeAuthority_Response&& Response) { // Aggregate is validated in SyncControlState.spec.cpp SyncControlBeforeTake.AppendAuthorityChange(TakeAuthority, Response.SyncControl); TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeTake == Manager.GetSyncControlledObjects()); }); }); It("Is correct after implicit authority change", [this]() { IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager(); // Removing the object will implicitly get rid of the object's authority and sync control ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeRelease = Manager.GetSyncControlledObjects(); FConcertReplication_ChangeStream_Request StreamChange; StreamChange.ObjectsToRemove.Add({ SenderStreamId, ObjectReplicator->TestObject }); Manager.ChangeStream(StreamChange) .Next([this, &Manager, &StreamChange, &SyncControlBeforeRelease](FConcertReplication_ChangeStream_Response&& Response) { // Aggregate is validated in SyncControlState.spec.cpp SyncControlBeforeRelease.AppendStreamChange(StreamChange); TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects()); }); }); })
```

<a id="sym-148452"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 31 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10102
```

Лямбда AST · строки 31–43

```
30 Захват лямбды — [this]
32 Записывает в Server значение MakeShared<FReplicationServer>(*this)
33 Записывает в Sender значение &Server->ConnectClient()
34 Записывает в Receiver значение &Server->ConnectClient()
36 Записывает в ObjectReplicator значение MakeShared<FObjectTestReplicator>()
38 Вызывает Sender->JoinReplication(ObjectReplicator->CreateSenderArgs(SenderStreamId))
40 Вызывает Sender->GetBridgeMock().InjectAvailableObject(*ObjectReplicator->TestObject)
42 Вызывает Sender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject })
```

<a id="sym-148453"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 45 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10202
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — [this]
47 Вызывает Server.Reset()
48 Вызывает ObjectReplicator.Reset()
```

<a id="sym-148454"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 52 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10302()
```

Лямбда AST · строки 52–68

```
51 Захват лямбды — [this]
53 Вызывает It("Client will not attempt to replicate", [this]() { ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { AddError(TEXT("Sending client replicated object even though they did not have permission.")); }); ObjectReplicator->TestValuesWereNotReplicated(*this); // This will cause the server to send a sync control event Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereReplicated(*this); })
```

<a id="sym-148455"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10302::__anon369ff7f10402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 54 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10302::__anon369ff7f10402()
```

Лямбда AST · строки 54–67

```
53 Захват лямбды — [this]
55 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { AddError(TEXT("Sending client replicated object even though they did not have permission.")); })
60 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
63 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
65 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId })
66 Вызывает ObjectReplicator->TestValuesWereReplicated(*this)
```

<a id="sym-148456"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10302::__anon369ff7f10402::__anon369ff7f10502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 57 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10302::__anon369ff7f10402::__anon369ff7f10502(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [this]
58 Вызывает AddError(TEXT("Sending client replicated object even though they did not have permission."))
```

<a id="sym-148457"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 71 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10602()
```

Лямбда AST · строки 71–90

```
70 Захват лямбды — [this]
72 Вызывает It("Server grants sync control", [this]() { bool bReceivedControlEvent = false; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1); const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Is allowed to replicate"), bMayReplicate && *bMayReplicate); }); // This will cause the server to send a sync control event Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); TestTrue(TEXT("Server sent sync control event"), bReceivedControlEvent); })
```

<a id="sym-148458"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10602::__anon369ff7f10702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 73 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10602::__anon369ff7f10702()
```

Лямбда AST · строки 73–89

```
72 Захват лямбды — [this]
74 Объявляет — bool bReceivedControlEvent = false;
75 Вызывает Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1); const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Is allowed to replicate"), bMayReplicate && *bMayReplicate); })
86 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
88 Вызывает TestTrue(TEXT("Server sent sync control event"), bReceivedControlEvent)
```

<a id="sym-148459"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10602::__anon369ff7f10702::__anon369ff7f10802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 77 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10602::__anon369ff7f10702::__anon369ff7f10802(const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event)
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [this, &bReceivedControlEvent]
78 Записывает в bReceivedControlEvent значение true
80 Вызывает TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1)
81 Объявляет — const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject });
82 Вызывает TestTrue(TEXT("Is allowed to replicate"), bMayReplicate && *bMayReplicate)
```

<a id="sym-148460"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 93 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902()
```

Лямбда AST · строки 93–116

```
92 Захват лямбды — [this]
94 Вызывает It("Client will not attempt to replicate", [this]() { // Like above, this will cause the server to send a sync control event... Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); // ... but we'll just simulate that the server revoked control for any reason
				FConcertReplication_ChangeSyncControl RevokeControl;
				RevokeControl.NewControlStates.Add(FConcertObjectInStreamID{ SenderStreamId, ObjectReplicator->TestObject }, false);
				Server->GetServerSessionMock()->SendCustomEvent(RevokeControl, Sender->GetClientSessionMock()->GetSessionClientEndpointId(), EConcertMessageFlags::ReliableOrdered);
				
				ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId },
					[this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
					{
						AddError(TEXT("Server: Sending client replicated object even though they did not have permission."));
					},
					[this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
					{
						// This error should not fire without the above error (if it does there's a bug in our testing framework) AddError(TEXT("Receiver: Sending client replicated object even though they did not have permission.")); }); ObjectReplicator->TestValuesWereNotReplicated(*this); })
```

<a id="sym-148461"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902::__anon369ff7f10a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 95 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902::__anon369ff7f10a02()
```

Лямбда AST · строки 95–115

```
94 Захват лямбды — [this]
97 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
100 Объявляет — FConcertReplication_ChangeSyncControl RevokeControl;
101 Вызывает RevokeControl.NewControlStates.Add(FConcertObjectInStreamID{ SenderStreamId, ObjectReplicator->TestObject }, false)
102 Вызывает Server->GetServerSessionMock()->SendCustomEvent(RevokeControl, Sender->GetClientSessionMock()->GetSessionClientEndpointId(), EConcertMessageFlags::ReliableOrdered)
104 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { AddError(TEXT("Server: Sending client replicated object even though they did not have permission.")); }, [this](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { // This error should not fire without the above error (if it does there's a bug in our testing framework) AddError(TEXT("Receiver: Sending client replicated object even though they did not have permission.")); })
114 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148462"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902::__anon369ff7f10a02::__anon369ff7f10b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 106 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902::__anon369ff7f10a02::__anon369ff7f10b02(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [this]
107 Вызывает AddError(TEXT("Server: Sending client replicated object even though they did not have permission."))
```

<a id="sym-148463"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902::__anon369ff7f10a02::__anon369ff7f10c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 110 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10902::__anon369ff7f10a02::__anon369ff7f10c02(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this]
112 Вызывает AddError(TEXT("Receiver: Sending client replicated object even though they did not have permission."))
```

<a id="sym-148464"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 119 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02()
```

Лямбда AST · строки 119–151

```
118 Захват лямбды — [this]
121 Вызывает BeforeEach([this]() { Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); })
123 Вызывает It("Client will stop replicating", [this]() { // Sanity test that sending works ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereReplicated(*this); Receiver->GetClientReplicationManager().LeaveReplicationSession(); ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); })
134 Вызывает It("Server revokes sync control from 1st client", [this]() { bool bReceivedControlEvent = false; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1); const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Is not allowed to replicate"), bMayReplicate && !*bMayReplicate); }); // And now we check that the 2nd sync control event is received. Receiver->GetClientReplicationManager().LeaveReplicationSession(); TestTrue(TEXT("Server sent sync control event"), bReceivedControlEvent); })
```

<a id="sym-148465"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f10e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 121 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f10e02()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this]
121 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
```

<a id="sym-148466"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f10f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 124 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f10f02()
```

Лямбда AST · строки 124–132

```
123 Захват лямбды — [this]
126 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId })
127 Вызывает ObjectReplicator->TestValuesWereReplicated(*this)
129 Вызывает Receiver->GetClientReplicationManager().LeaveReplicationSession()
130 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId })
131 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148467"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f11002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 135 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f11002()
```

Лямбда AST · строки 135–150

```
134 Захват лямбды — [this]
136 Объявляет — bool bReceivedControlEvent = false;
137 Вызывает Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1); const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject }); TestTrue(TEXT("Is not allowed to replicate"), bMayReplicate && !*bMayReplicate); })
148 Вызывает Receiver->GetClientReplicationManager().LeaveReplicationSession()
149 Вызывает TestTrue(TEXT("Server sent sync control event"), bReceivedControlEvent)
```

<a id="sym-148468"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f11002::__anon369ff7f11102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 139 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f10d02::__anon369ff7f11002::__anon369ff7f11102(const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event)
```

Лямбда AST · строки 139–145

```
138 Захват лямбды — [this, &bReceivedControlEvent]
140 Записывает в bReceivedControlEvent значение true
142 Вызывает TestEqual(TEXT("Update has 1 object"), Event.NewControlStates.Num(), 1)
143 Объявляет — const bool* bMayReplicate = Event.NewControlStates.Find({ SenderStreamId, ObjectReplicator->TestObject });
144 Вызывает TestTrue(TEXT("Is not allowed to replicate"), bMayReplicate && !*bMayReplicate)
```

<a id="sym-148469"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 154 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202()
```

Лямбда AST · строки 154–200

```
153 Захват лямбды — [this]
155 Вызывает It("Sync control is granted only on first join and revoked only on last leave.", [this]() { FReplicationClient& ThirdClient = Server->ConnectClient(); bool bReceivedControlEvent = false; Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; }); // 2nd client joining sends the event Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); TestTrue(TEXT("2nd client joining causes sync control to be sent"), bReceivedControlEvent); // 3rd client joining does not send the event because the sender is now sending to clients 2 & 3 bReceivedControlEvent = false; ThirdClient.JoinReplicationAsListener({ ObjectReplicator->TestObject }); TestFalse(TEXT("3rd receiver joining does not cause any sync control to be sent"), bReceivedControlEvent); // 2nd client leaving does not send because the sender is still allowed to send to client 3 bReceivedControlEvent = false; Receiver->GetClientReplicationManager().LeaveReplicationSession(); TestFalse(TEXT("2nd receiver leaving does not cause any sync control to be sent"), bReceivedControlEvent); // 3rd client leaving does cause the event to be sent bReceivedControlEvent = false; ThirdClient.GetClientReplicationManager().LeaveReplicationSession(); TestTrue(TEXT("3rd receiver causes a sync control to be sent"), bReceivedControlEvent); })
186 Вызывает It("Replication continues to work when only 1 client leaves", [this]() { FReplicationClient& ThirdClient = Server->ConnectClient(); Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); ThirdClient.JoinReplicationAsListener({ ObjectReplicator->TestObject }); // This should not send any sync control event because the 3rd client is still there (tested in previous case) ... Receiver->GetClientReplicationManager().LeaveReplicationSession(); // ... hence replication still works, too. ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(ThirdClient), { SenderStreamId }); ObjectReplicator->TestValuesWereReplicated(*this); })
```

<a id="sym-148470"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202::__anon369ff7f11302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 156 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202::__anon369ff7f11302()
```

Лямбда AST · строки 156–184

```
155 Захват лямбды — [this]
157 Объявляет — FReplicationClient& ThirdClient = Server->ConnectClient();
159 Объявляет — bool bReceivedControlEvent = false;
160 Вызывает Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this, &bReceivedControlEvent](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { bReceivedControlEvent = true; })
167 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
168 Вызывает TestTrue(TEXT("2nd client joining causes sync control to be sent"), bReceivedControlEvent)
171 Записывает в bReceivedControlEvent значение false
172 Вызывает ThirdClient.JoinReplicationAsListener({ ObjectReplicator->TestObject })
173 Вызывает TestFalse(TEXT("3rd receiver joining does not cause any sync control to be sent"), bReceivedControlEvent)
176 Записывает в bReceivedControlEvent значение false
177 Вызывает Receiver->GetClientReplicationManager().LeaveReplicationSession()
178 Вызывает TestFalse(TEXT("2nd receiver leaving does not cause any sync control to be sent"), bReceivedControlEvent)
181 Записывает в bReceivedControlEvent значение false
182 Вызывает ThirdClient.GetClientReplicationManager().LeaveReplicationSession()
183 Вызывает TestTrue(TEXT("3rd receiver causes a sync control to be sent"), bReceivedControlEvent)
```

<a id="sym-148471"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202::__anon369ff7f11302::__anon369ff7f11402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 162 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202::__anon369ff7f11302::__anon369ff7f11402(const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [this, &bReceivedControlEvent]
163 Записывает в bReceivedControlEvent значение true
```

<a id="sym-148472"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202::__anon369ff7f11502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 187 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11202::__anon369ff7f11502()
```

Лямбда AST · строки 187–199

```
186 Захват лямбды — [this]
188 Объявляет — FReplicationClient& ThirdClient = Server->ConnectClient();
190 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
191 Вызывает ThirdClient.JoinReplicationAsListener({ ObjectReplicator->TestObject })
194 Вызывает Receiver->GetClientReplicationManager().LeaveReplicationSession()
197 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(ThirdClient), { SenderStreamId })
198 Вызывает ObjectReplicator->TestValuesWereReplicated(*this)
```

<a id="sym-148473"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 203 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602()
```

Лямбда AST · строки 203–256

```
202 Захват лямбды — [this]
204 Вызывает BeforeEach([this]() { // Joining the 2nd client will cause the server to give the sender client sync control Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); // No events are sent for authority changes, see FConcertReplication_ChangeSyncControl documentation. Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { AddError(TEXT("No sync event was supposed to be sent.")); }); })
217 Вызывает It("Client loses sync control when giving up authority explicitly", [this]() { Sender->GetClientReplicationManager().ReleaseAuthorityOf({ ObjectReplicator->TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { // Server did not include the sync loss because the change is implicit (documentation). TestTrue(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.IsEmpty()); }); // This tests that the sender no longer has sync control ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); })
231 Вызывает It("Client loses sync control when giving up authority implicitly", [this]() { FConcertReplication_ChangeStream_Request StreamChange; StreamChange.ObjectsToRemove.Add({ SenderStreamId, ObjectReplicator->TestObject }); Sender->GetClientReplicationManager().ChangeStream(StreamChange); // This tests that the sender no longer has sync control ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId }); ObjectReplicator->TestValuesWereNotReplicated(*this); })
242 Вызывает It("Client gets sync control again when taking back authority", [this]() { Sender->GetClientReplicationManager().ReleaseAuthorityOf({ ObjectReplicator->TestObject }); Sender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { // The server should instantly give sync control because there is another client TestEqual(TEXT("SyncControl.Num() == 1"), Response.SyncControl.NewControlStates.Num(), 1); const FConcertObjectInStreamID ObjectId { SenderStreamId, ObjectReplicator->TestObject }; const bool* bNewState =Response.SyncControl.NewControlStates.Find(ObjectId); TestTrue(TEXT("TestObject is enabled again"), bNewState && *bNewState); }); })
```

<a id="sym-148474"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 205 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11702()
```

Лямбда AST · строки 205–215

```
204 Захват лямбды — [this]
207 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
210 Вызывает Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { AddError(TEXT("No sync event was supposed to be sent.")); })
```

<a id="sym-148475"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11702::__anon369ff7f11802

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 212 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11702::__anon369ff7f11802(const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [this]
213 Вызывает AddError(TEXT("No sync event was supposed to be sent."))
```

<a id="sym-148476"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11902

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 218 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11902()
```

Лямбда AST · строки 218–229

```
217 Захват лямбды — [this]
219 Вызывает Sender->GetClientReplicationManager().ReleaseAuthorityOf({ ObjectReplicator->TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { // Server did not include the sync loss because the change is implicit (documentation). TestTrue(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.IsEmpty()); })
227 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId })
228 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148477"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11902::__anon369ff7f11a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 221 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11902::__anon369ff7f11a02(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — [this]
223 Вызывает TestTrue(TEXT("SyncControl.IsEmpty()"), Response.SyncControl.IsEmpty())
```

<a id="sym-148478"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 232 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11b02()
```

Лямбда AST · строки 232–240

```
231 Захват лямбды — [this]
233 Объявляет — FConcertReplication_ChangeStream_Request StreamChange;
234 Вызывает StreamChange.ObjectsToRemove.Add({ SenderStreamId, ObjectReplicator->TestObject })
235 Вызывает Sender->GetClientReplicationManager().ChangeStream(StreamChange)
238 Вызывает ObjectReplicator->SimulateSendObjectToReceiver(*this, MakeSenderToReceiverContext(), { SenderStreamId })
239 Вызывает ObjectReplicator->TestValuesWereNotReplicated(*this)
```

<a id="sym-148479"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 243 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11c02()
```

Лямбда AST · строки 243–255

```
242 Захват лямбды — [this]
244 Вызывает Sender->GetClientReplicationManager().ReleaseAuthorityOf({ ObjectReplicator->TestObject })
245 Вызывает Sender->GetClientReplicationManager().TakeAuthorityOver({ ObjectReplicator->TestObject }) .Next([this](FConcertReplication_ChangeAuthority_Response&& Response) { // The server should instantly give sync control because there is another client TestEqual(TEXT("SyncControl.Num() == 1"), Response.SyncControl.NewControlStates.Num(), 1); const FConcertObjectInStreamID ObjectId { SenderStreamId, ObjectReplicator->TestObject }; const bool* bNewState =Response.SyncControl.NewControlStates.Find(ObjectId); TestTrue(TEXT("TestObject is enabled again"), bNewState && *bNewState); })
```

<a id="sym-148480"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11c02::__anon369ff7f11d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 247 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11602::__anon369ff7f11c02::__anon369ff7f11d02(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 247–254

```
246 Захват лямбды — [this]
249 Вызывает TestEqual(TEXT("SyncControl.Num() == 1"), Response.SyncControl.NewControlStates.Num(), 1)
251 Объявляет — const FConcertObjectInStreamID ObjectId { SenderStreamId, ObjectReplicator->TestObject };
252 Объявляет — const bool* bNewState =Response.SyncControl.NewControlStates.Find(ObjectId);
253 Вызывает TestTrue(TEXT("TestObject is enabled again"), bNewState && *bNewState)
```

<a id="sym-148481"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 260 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02()
```

Лямбда AST · строки 260–324

```
259 Захват лямбды — [this]
262 Вызывает BeforeEach([this]() { Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject }); // No events are sent for joins nor authority changes, see FConcertReplication_ChangeSyncControl documentation. Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { AddError(TEXT("Server sent sync control event.")); }); })
274 Вызывает It("Is correct after join", [this] { IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager(); TestEqual("NumSyncControlledObjects() == 1", Manager.NumSyncControlledObjects(), 1); TestTrue("HasSyncControl()", Manager.HasSyncControl({ SenderStreamId, ObjectReplicator->TestObject })); })
281 Вызывает It("Is correct after explicit authority change", [this]() { IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager(); // First release authority over the object and test that the client's local sync control cache updates correctly.
				ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeRelease = Manager.GetSyncControlledObjects();
				FConcertReplication_ChangeAuthority_Request ReleaseAuthority { .ReleaseAuthority = { { ObjectReplicator->TestObject, {{ SenderStreamId }} } } };
				Manager.RequestAuthorityChange(ReleaseAuthority)
					.Next([this, &Manager, &ReleaseAuthority, &SyncControlBeforeRelease](FConcertReplication_ChangeAuthority_Response&& Response)
					{
						// Aggregate is validated in SyncControlState.spec.cpp
						SyncControlBeforeRelease.AppendAuthorityChange(ReleaseAuthority, Response.SyncControl);
						TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects());
					});

				// Now take back authority and test that the client's local sync control cache updates correctly. ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeTake = Manager.GetSyncControlledObjects(); FConcertReplication_ChangeAuthority_Request TakeAuthority { .TakeAuthority = { { ObjectReplicator->TestObject, {{ SenderStreamId }} } } }; Manager.RequestAuthorityChange(ReleaseAuthority) .Next([this, &Manager, &SyncControlBeforeTake, &TakeAuthority](FConcertReplication_ChangeAuthority_Response&& Response) { // Aggregate is validated in SyncControlState.spec.cpp SyncControlBeforeTake.AppendAuthorityChange(TakeAuthority, Response.SyncControl); TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeTake == Manager.GetSyncControlledObjects()); }); })
308 Вызывает It("Is correct after implicit authority change", [this]() { IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager(); // Removing the object will implicitly get rid of the object's authority and sync control ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeRelease = Manager.GetSyncControlledObjects(); FConcertReplication_ChangeStream_Request StreamChange; StreamChange.ObjectsToRemove.Add({ SenderStreamId, ObjectReplicator->TestObject }); Manager.ChangeStream(StreamChange) .Next([this, &Manager, &StreamChange, &SyncControlBeforeRelease](FConcertReplication_ChangeStream_Response&& Response) { // Aggregate is validated in SyncControlState.spec.cpp SyncControlBeforeRelease.AppendStreamChange(StreamChange); TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects()); }); })
```

<a id="sym-148482"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f11f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 263 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f11f02()
```

Лямбда AST · строки 263–272

```
262 Захват лямбды — [this]
264 Вызывает Receiver->JoinReplicationAsListener({ ObjectReplicator->TestObject })
267 Вызывает Sender->GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>( [this](const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event) { AddError(TEXT("Server sent sync control event.")); })
```

<a id="sym-148483"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f11f02::__anon369ff7f12002

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 269 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f11f02::__anon369ff7f12002(const FConcertSessionContext&, const FConcertReplication_ChangeSyncControl& Event)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this]
270 Вызывает AddError(TEXT("Server sent sync control event."))
```

<a id="sym-148484"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 275 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12102
```

Лямбда AST · строки 275–279

```
274 Захват лямбды — [this]
276 Объявляет — IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager();
277 Вызывает TestEqual("NumSyncControlledObjects() == 1", Manager.NumSyncControlledObjects(), 1)
278 Вызывает TestTrue("HasSyncControl()", Manager.HasSyncControl({ SenderStreamId, ObjectReplicator->TestObject }))
```

<a id="sym-148485"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 282 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12202()
```

Лямбда AST · строки 282–306

```
281 Захват лямбды — [this]
283 Объявляет — IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager();
286 Объявляет — ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeRelease = Manager.GetSyncControlledObjects();
287 Объявляет — FConcertReplication_ChangeAuthority_Request ReleaseAuthority { .ReleaseAuthority = { { ObjectReplicator->TestObject, {{ SenderStreamId }} } } };
288 Вызывает Manager.RequestAuthorityChange(ReleaseAuthority) .Next([this, &Manager, &ReleaseAuthority, &SyncControlBeforeRelease](FConcertReplication_ChangeAuthority_Response&& Response) { // Aggregate is validated in SyncControlState.spec.cpp SyncControlBeforeRelease.AppendAuthorityChange(ReleaseAuthority, Response.SyncControl); TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects()); })
297 Объявляет — ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeTake = Manager.GetSyncControlledObjects();
298 Объявляет — FConcertReplication_ChangeAuthority_Request TakeAuthority { .TakeAuthority = { { ObjectReplicator->TestObject, {{ SenderStreamId }} } } };
299 Вызывает Manager.RequestAuthorityChange(ReleaseAuthority) .Next([this, &Manager, &SyncControlBeforeTake, &TakeAuthority](FConcertReplication_ChangeAuthority_Response&& Response) { // Aggregate is validated in SyncControlState.spec.cpp SyncControlBeforeTake.AppendAuthorityChange(TakeAuthority, Response.SyncControl); TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeTake == Manager.GetSyncControlledObjects()); })
```

<a id="sym-148486"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12202::__anon369ff7f12302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 290 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12202::__anon369ff7f12302(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 290–294

```
289 Захват лямбды — [this, &Manager, &ReleaseAuthority, &SyncControlBeforeRelease]
292 Вызывает SyncControlBeforeRelease.AppendAuthorityChange(ReleaseAuthority, Response.SyncControl)
293 Вызывает TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects())
```

<a id="sym-148487"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12202::__anon369ff7f12402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 301 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12202::__anon369ff7f12402(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 301–305

```
300 Захват лямбды — [this, &Manager, &SyncControlBeforeTake, &TakeAuthority]
303 Вызывает SyncControlBeforeTake.AppendAuthorityChange(TakeAuthority, Response.SyncControl)
304 Вызывает TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeTake == Manager.GetSyncControlledObjects())
```

<a id="sym-148488"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 309 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12502()
```

Лямбда AST · строки 309–323

```
308 Захват лямбды — [this]
310 Объявляет — IConcertClientReplicationManager& Manager = Sender->GetClientReplicationManager();
313 Объявляет — ConcertSyncCore::Replication::FSyncControlState SyncControlBeforeRelease = Manager.GetSyncControlledObjects();
314 Объявляет — FConcertReplication_ChangeStream_Request StreamChange;
315 Вызывает StreamChange.ObjectsToRemove.Add({ SenderStreamId, ObjectReplicator->TestObject })
316 Вызывает Manager.ChangeStream(StreamChange) .Next([this, &Manager, &StreamChange, &SyncControlBeforeRelease](FConcertReplication_ChangeStream_Response&& Response) { // Aggregate is validated in SyncControlState.spec.cpp SyncControlBeforeRelease.AppendStreamChange(StreamChange); TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects()); })
```

<a id="sym-148489"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12502::__anon369ff7f12602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/SyncControl.spec.cpp, строка 318 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationSyncControlSpec::Define::__anon369ff7f11e02::__anon369ff7f12502::__anon369ff7f12602(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 318–322

```
317 Захват лямбды — [this, &Manager, &StreamChange, &SyncControlBeforeRelease]
320 Вызывает SyncControlBeforeRelease.AppendStreamChange(StreamChange)
321 Вызывает TestTrue(TEXT("Client predicted correctly"), SyncControlBeforeRelease == Manager.GetSyncControlledObjects())
```

<a id="sym-148490"></a>

## FNativeStruct::Serialize

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/TestReflectionObject.h, строка 17 · function

```
bool FNativeStruct::Serialize(FArchive & Ar)
```

AST · строки 17–21

```
19 Операция — Ar << Float
20 Возвращает true
```

<a id="sym-148491"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/TestReflectionObject.h, строка 24 · function

```
uint32 GetTypeHash(const FNativeStruct & Struct)
```

Возвращает результат GetTypeHash с аргументами Struct.Float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetTypeHash(Struct.Float)
```

<a id="sym-148492"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/TestReflectionObject.h, строка 81 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FTestReflectionDelegate)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestReflectionDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-148493"></a>

## UE::ConcertSyncTests::Replication::UI::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/UI/GenericReplicationStreamModel.spec.cpp, строка 23 · prototype

```
UE::ConcertSyncTests::Replication::UI::END_DEFINE_SPEC(FReplicationStreamSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-148494"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/UI/GenericReplicationStreamModel.spec.cpp, строка 25 · function

```
void UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define()
```

AST · строки 25–81

```
27 Записывает в Object значение GetMutableDefault<UTestReflectionObject>()
28 Записывает в Prop_TestStruct значение FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("TestStruct") })
30 Записывает в Prop_TestStruct_Nested значение FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("TestStruct"), TEXT("Nested") })
32 Записывает в Prop_TestStruct_Nested_Vector значение FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("TestStruct"), TEXT("Nested"), TEXT("Vector") })
34 Записывает в Prop_TestStruct_Nested_Vector_X значение FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("TestStruct"), TEXT("Nested"), TEXT("Vector"), TEXT("X") })
36 Записывает в Prop_TestStruct_NestedArray значение FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("TestStruct"), TEXT("NestedArray") })
38 Записывает в Prop_TestStruct_NestedArray_Value значение FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("TestStruct"), TEXT("NestedArray"), TEXT("Value") })
41 Вызывает BeforeEach([this] { if (!Prop_TestStruct || !Prop_TestStruct_Nested || !Prop_TestStruct_Nested_Vector || !Prop_TestStruct_Nested_Vector_X ||! Prop_TestStruct_NestedArray || !Prop_TestStruct_NestedArray_Value) { AddError(TEXT("FConcertPropertyChain::CreateFromPath failed")); } ReplicationMap = FConcertObjectReplicationMap{}; Model = UE::ConcertSharedSlate::CreateBaseStreamModel(&ReplicationMap); Model->AddObjects({ Object }); })
53 Вызывает Describe("Adding a property", [this]() { It("Adds all parent properties", [this]() { Model->AddProperties(Object, { *Prop_TestStruct_Nested_Vector_X }); TestEqual(TEXT("4 properties added"), Model->GetAllProperties(Object).Num(), 4); TestTrue(TEXT("TestStruct"), Model->HasProperty(Object, *Prop_TestStruct)); TestTrue(TEXT("TestStruct.Nested"), Model->HasProperty(Object, *Prop_TestStruct_Nested)); TestTrue(TEXT("TestStruct.Nested.Vector"), Model->HasProperty(Object, *Prop_TestStruct_Nested_Vector)); TestTrue(TEXT("TestStruct.Nested.Vector.X"), Model->HasProperty(Object, *Prop_TestStruct_Nested_Vector_X)); }); })
67 Вызывает Describe("Removing a property", [this]() { It("Should remove parent properties left with 0 children", [this]() { Model->AddProperties(Object, { *Prop_TestStruct_Nested_Vector_X, *Prop_TestStruct_NestedArray_Value }); Model->RemoveProperties(Object, { *Prop_TestStruct_Nested_Vector_X }); // Remove TestStruct.Nested.Vector and TestStruct.Nested as well but not TestStruct since it still references TestStruct.NestedArray. TestEqual(TEXT("3 properties remain"), Model->GetAllProperties(Object).Num(), 3); TestTrue(TEXT("TestStruct"), Model->HasProperty(Object, *Prop_TestStruct)); TestTrue(TEXT("TestStruct.Nested.NestedArray"), Model->HasProperty(Object, *Prop_TestStruct_NestedArray)); TestTrue(TEXT("TestStruct.Nested.NestedArray.Value"), Model->HasProperty(Object, *Prop_TestStruct_NestedArray_Value)); }); })
```

<a id="sym-148495"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/UI/GenericReplicationStreamModel.spec.cpp, строка 42 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540102
```

Лямбда AST · строки 42–51

```
41 Захват лямбды — [this]
43 Если (!Prop_TestStruct || !Prop_TestStruct_Nested || !Prop_TestStruct_Nested_Vector || !Prop_TestStruct_Nested_Vector_X ||! Prop_TestStruct_NestedArray || !Prop_TestStruct_NestedArray_Value)
45   Вызывает AddError(TEXT("FConcertPropertyChain::CreateFromPath failed"))
48 Записывает в ReplicationMap значение FConcertObjectReplicationMap{}
49 Записывает в Model значение UE::ConcertSharedSlate::CreateBaseStreamModel(&ReplicationMap)
50 Вызывает Model->AddObjects({ Object })
```

<a id="sym-148496"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/UI/GenericReplicationStreamModel.spec.cpp, строка 54 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540202()
```

Лямбда AST · строки 54–65

```
53 Захват лямбды — [this]
55 Вызывает It("Adds all parent properties", [this]() { Model->AddProperties(Object, { *Prop_TestStruct_Nested_Vector_X }); TestEqual(TEXT("4 properties added"), Model->GetAllProperties(Object).Num(), 4); TestTrue(TEXT("TestStruct"), Model->HasProperty(Object, *Prop_TestStruct)); TestTrue(TEXT("TestStruct.Nested"), Model->HasProperty(Object, *Prop_TestStruct_Nested)); TestTrue(TEXT("TestStruct.Nested.Vector"), Model->HasProperty(Object, *Prop_TestStruct_Nested_Vector)); TestTrue(TEXT("TestStruct.Nested.Vector.X"), Model->HasProperty(Object, *Prop_TestStruct_Nested_Vector_X)); })
```

<a id="sym-148497"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540202::__anon31b2fc540302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/UI/GenericReplicationStreamModel.spec.cpp, строка 56 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540202::__anon31b2fc540302()
```

Лямбда AST · строки 56–64

```
55 Захват лямбды — [this]
57 Вызывает Model->AddProperties(Object, { *Prop_TestStruct_Nested_Vector_X })
59 Вызывает TestEqual(TEXT("4 properties added"), Model->GetAllProperties(Object).Num(), 4)
60 Вызывает TestTrue(TEXT("TestStruct"), Model->HasProperty(Object, *Prop_TestStruct))
61 Вызывает TestTrue(TEXT("TestStruct.Nested"), Model->HasProperty(Object, *Prop_TestStruct_Nested))
62 Вызывает TestTrue(TEXT("TestStruct.Nested.Vector"), Model->HasProperty(Object, *Prop_TestStruct_Nested_Vector))
63 Вызывает TestTrue(TEXT("TestStruct.Nested.Vector.X"), Model->HasProperty(Object, *Prop_TestStruct_Nested_Vector_X))
```

<a id="sym-148498"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/UI/GenericReplicationStreamModel.spec.cpp, строка 68 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540402()
```

Лямбда AST · строки 68–80

```
67 Захват лямбды — [this]
69 Вызывает It("Should remove parent properties left with 0 children", [this]() { Model->AddProperties(Object, { *Prop_TestStruct_Nested_Vector_X, *Prop_TestStruct_NestedArray_Value }); Model->RemoveProperties(Object, { *Prop_TestStruct_Nested_Vector_X }); // Remove TestStruct.Nested.Vector and TestStruct.Nested as well but not TestStruct since it still references TestStruct.NestedArray. TestEqual(TEXT("3 properties remain"), Model->GetAllProperties(Object).Num(), 3); TestTrue(TEXT("TestStruct"), Model->HasProperty(Object, *Prop_TestStruct)); TestTrue(TEXT("TestStruct.Nested.NestedArray"), Model->HasProperty(Object, *Prop_TestStruct_NestedArray)); TestTrue(TEXT("TestStruct.Nested.NestedArray.Value"), Model->HasProperty(Object, *Prop_TestStruct_NestedArray_Value)); })
```

<a id="sym-148499"></a>

## UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540402::__anon31b2fc540502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/UI/GenericReplicationStreamModel.spec.cpp, строка 70 · function

```
UE::ConcertSyncTests::Replication::UI::FReplicationStreamSpec::Define::__anon31b2fc540402::__anon31b2fc540502()
```

Лямбда AST · строки 70–79

```
69 Захват лямбды — [this]
71 Вызывает Model->AddProperties(Object, { *Prop_TestStruct_Nested_Vector_X, *Prop_TestStruct_NestedArray_Value })
72 Вызывает Model->RemoveProperties(Object, { *Prop_TestStruct_Nested_Vector_X })
75 Вызывает TestEqual(TEXT("3 properties remain"), Model->GetAllProperties(Object).Num(), 3)
76 Вызывает TestTrue(TEXT("TestStruct"), Model->HasProperty(Object, *Prop_TestStruct))
77 Вызывает TestTrue(TEXT("TestStruct.Nested.NestedArray"), Model->HasProperty(Object, *Prop_TestStruct_NestedArray))
78 Вызывает TestTrue(TEXT("TestStruct.Nested.NestedArray.Value"), Model->HasProperty(Object, *Prop_TestStruct_NestedArray_Value))
```

<a id="sym-148500"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::FChangeStreamsTestBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 16 · function

```
UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::FChangeStreamsTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 16–18

```
17 Инициализирует — : FSendReceiveGenericTestBase(InName, bInComplexTask)
18 Пустое тело функции.
```

<a id="sym-148501"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 20 · function

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperties(const UTestReflectionObject & TestObject,FConcertReplicationStream & Stream)
```

AST · строки 20–26

```
22 Объявляет — FConcertPropertySelection Properties;
23 Вызывает AddFloatProperty(Properties)
24 Объявляет — const FConcertReplicatedObjectInfo AllProperties { TestObject.GetClass(), MoveTemp(Properties) };
25 Вызывает Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Add(&TestObject, AllProperties)
```

<a id="sym-148502"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateFloatPropertyStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 28 · function

```
TTuple<FGuid,FConcertReplicationStream> UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateFloatPropertyStream(const UTestReflectionObject & TestObject,FConcertObjectReplicationSettings DefaultFrequencySettings)
```

AST · строки 28–41

```
33 Объявляет — const FGuid NewStreamId = FGuid::NewGuid();
36 Объявляет — FConcertReplicationStream SendingStream;
37 Записывает в SendingStream.BaseDescription.Identifier значение NewStreamId
38 Записывает в SendingStream.BaseDescription.FrequencySettings.Defaults значение DefaultFrequencySettings
39 Вызывает AddFloatProperties(TestObject, SendingStream)
40 Возвращает { NewStreamId, SendingStream }
```

<a id="sym-148503"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateVectorPropertyStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 43 · function

```
TTuple<FGuid,FConcertReplicationStream> UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateVectorPropertyStream(const UTestReflectionObject & TestObject,FConcertObjectReplicationSettings DefaultFrequencySettings)
```

AST · строки 43–59

```
48 Объявляет — const FGuid NewStreamId = FGuid::NewGuid();
49 Объявляет — FConcertPropertySelection Properties;
50 Вызывает AddVectorProperty(Properties)
53 Объявляет — const FConcertReplicatedObjectInfo AllProperties { TestObject.GetClass(), MoveTemp(Properties) };
54 Объявляет — FConcertReplicationStream SendingStream;
55 Записывает в SendingStream.BaseDescription.Identifier значение NewStreamId
56 Вызывает SendingStream.BaseDescription.ReplicationMap.ReplicatedObjects.Add(&TestObject, AllProperties)
57 Записывает в SendingStream.BaseDescription.FrequencySettings.Defaults значение DefaultFrequencySettings
58 Возвращает { NewStreamId, SendingStream }
```

<a id="sym-148504"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::GetPropertySelection

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 61 · function

```
FConcertPropertySelection & UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::GetPropertySelection(FConcertReplicationStream & Stream,const UTestReflectionObject & TestObject)
```

Границы Ctags · строки 61–64

```
63 Возвращает Stream.BaseDescription.ReplicationMap.ReplicatedObjects.FindOrAdd(&TestObject).PropertySelection
```

<a id="sym-148505"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 66 · function

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperty(FConcertPropertySelection & PropertySelection)
```

AST · строки 66–71

```
68 Объявляет — const FProperty* FloatProperty = UTestReflectionObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UTestReflectionObject, Float));
69 Объявляет — const FConcertPropertyChain PropertyChain(nullptr, *FloatProperty);
70 Вызывает PropertySelection.ReplicatedProperties.Add(PropertyChain)
```

<a id="sym-148506"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddVectorProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 73 · function

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddVectorProperty(FConcertPropertySelection & PropertySelection)
```

AST · строки 73–77

```
75 Вызывает PropertySelection.ReplicatedProperties.Add(*FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("Vector") }))
76 Вызывает PropertySelection.ReplicatedProperties.Add(*FConcertPropertyChain::CreateFromPath(*UTestReflectionObject::StaticClass(), { TEXT("Vector"), TEXT("X") }))
```

<a id="sym-148507"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ChangeStreamForSenderClientAndValidate

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 80 · function

```
TFuture<FConcertReplication_ChangeStream_Response> UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ChangeStreamForSenderClientAndValidate(const FString & InTestName,const FConcertReplication_ChangeStream_Request & Request,const TArray<FConcertBaseStreamInfo> & ExpectedStreams,EChangeStreamValidation ValidationFlags)
```

AST · строки 80–113

```
87 Объявляет — using namespace ConcertSyncClient::Replication;
89 Объявляет — bool bModifiedInitialStream = false;
90 Объявляет — TFuture<FConcertReplication_ChangeStream_Response> Future = ClientReplicationManager_Sender->ChangeStream(Request) .Next([this, &InTestName, ValidationFlags, &bModifiedInitialStream](FConcertReplication_ChangeStream_Response&& Response) { bModifiedInitialStream = true; const bool bValidatedErrorCode = !EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestWasHandled | EChangeStreamValidation::TestWasTimeout) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestWasHandled) && Response.ErrorCode == EReplicationResponseErrorCode::Handled) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestWasTimeout) && Response.ErrorCode == EReplicationResponseErrorCode::Timeout); TestTrue(FString::Printf(TEXT("%s: Validate error code"), *InTestName), bValidatedErrorCode); const bool bResponseValidationResult = !EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestResponseSuccess | EChangeStreamValidation::TestResponseFailed) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestResponseSuccess) && Response.IsSuccess()) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestResponseFailed) && Response.IsFailure()); TestTrue(FString::Printf(TEXT("%s: Validate response"), *InTestName), bResponseValidationResult); return Response; });
109 Вызывает TestTrue(FString::Printf(TEXT("%s > Modify Stream > Received response"), *InTestName), bModifiedInitialStream)
110 Вызывает ValidateSenderClientStreams(InTestName, ExpectedStreams)
112 Возвращает MoveTemp(Future)
```

<a id="sym-148508"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ChangeStreamForSenderClientAndValidate::__anon213df2270102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 92 · function

```
UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ChangeStreamForSenderClientAndValidate::__anon213df2270102(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 92–108

```
91 Захват лямбды — [this, &InTestName, ValidationFlags, &bModifiedInitialStream]
93 Записывает в bModifiedInitialStream значение true
95 Объявляет — const bool bValidatedErrorCode = !EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestWasHandled | EChangeStreamValidation::TestWasTimeout) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestWasHandled) && Response.ErrorCode == EReplicationResponseErrorCode::Handled) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestWasTimeout) && Response.ErrorCode == EReplicationResponseErrorCode::Timeout);
99 Вызывает TestTrue(FString::Printf(TEXT("%s: Validate error code"), *InTestName), bValidatedErrorCode)
101 Объявляет — const bool bResponseValidationResult = !EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestResponseSuccess | EChangeStreamValidation::TestResponseFailed) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestResponseSuccess) && Response.IsSuccess()) || (EnumHasAnyFlags(ValidationFlags, EChangeStreamValidation::TestResponseFailed) && Response.IsFailure());
105 Вызывает TestTrue(FString::Printf(TEXT("%s: Validate response"), *InTestName), bResponseValidationResult)
107 Возвращает Response
```

<a id="sym-148509"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 115 · function

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams(const FString & InTestName,const TArray<FConcertBaseStreamInfo> & ExpectedStreams)
```

AST · строки 115–137

```
117 Объявляет — using namespace ConcertSyncClient::Replication;
120 Объявляет — bool bQueriedClientInfo = false;
121 Объявляет — const FGuid SenderId = Client_Sender->ClientSessionMock->GetSessionClientEndpointId();
122 Вызывает ClientReplicationManager_Receiver->QueryClientInfo({{ { SenderId } }}) .Next([this, &InTestName, &bQueriedClientInfo, &ExpectedStreams, &SenderId](FConcertReplication_QueryReplicationInfo_Response&& Response) { bQueriedClientInfo = true; TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled); const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderId); const bool bRegisteredAndQueriedStreamsAreEqual = Info->Streams == ExpectedStreams; TestTrue(FString::Printf(TEXT("%s > Registered and queried streams are equal"), *InTestName), bRegisteredAndQueriedStreamsAreEqual); })
133 Объявляет — const TArray<FConcertReplicationStream> LocalStreams = ClientReplicationManager_Sender->GetRegisteredStreams();
134 Объявляет — TArray<FConcertBaseStreamInfo> TransformedLocalStreams;
135 Вызывает Algo::Transform(LocalStreams, TransformedLocalStreams, [](const FConcertReplicationStream& Stream){ return Stream.BaseDescription; })
136 Вызывает TestEqual(FString::Printf(TEXT("%s > Local streams match registered streams"), *InTestName), TransformedLocalStreams, ExpectedStreams)
```

<a id="sym-148510"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams::__anon213df2270202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 124 · function

```
UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams::__anon213df2270202(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 124–130

```
123 Захват лямбды — [this, &InTestName, &bQueriedClientInfo, &ExpectedStreams, &SenderId]
125 Записывает в bQueriedClientInfo значение true
126 Вызывает TestTrue(TEXT("ErrorCode == Handled"), Response.ErrorCode == EReplicationResponseErrorCode::Handled)
127 Объявляет — const FConcertQueriedClientInfo* Info = Response.ClientInfo.Find(SenderId);
128 Объявляет — const bool bRegisteredAndQueriedStreamsAreEqual = Info->Streams == ExpectedStreams;
129 Вызывает TestTrue(FString::Printf(TEXT("%s > Registered and queried streams are equal"), *InTestName), bRegisteredAndQueriedStreamsAreEqual)
```

<a id="sym-148511"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams::__anon213df2270302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.cpp, строка 135 · function

```
UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams::__anon213df2270302(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — []
135 Возвращает Stream.BaseDescription
```

<a id="sym-148512"></a>

## UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 31 · prototype

```
UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS(EChangeStreamValidation)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-148513"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::FChangeStreamsTestBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 43 · prototype

```
UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::FChangeStreamsTestBase(const FString & InName,const bool bInComplexTask)
```

[Разбор связанной реализации](symbols-0149.md#sym-148500)

<a id="sym-148514"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 51 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateSenderArgs()
```

AST · строки 51–51

```
51 Возвращает SenderArgs
```

<a id="sym-148515"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateReceiverArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 52 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateReceiverArgs()
```

AST · строки 52–52

```
52 Возвращает ReceiverArgs
```

<a id="sym-148516"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 55 · prototype

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperties(const UTestReflectionObject & TestObject,FConcertReplicationStream & Stream)
```

[Разбор связанной реализации](symbols-0149.md#sym-148501)

<a id="sym-148517"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateFloatPropertyStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 57 · prototype

```
TTuple<FGuid,FConcertReplicationStream> UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateFloatPropertyStream(const UTestReflectionObject & TestObject,FConcertObjectReplicationSettings DefaultFrequencySettings={ EConcertObjectReplicationMode::Realtime } )
```

[Разбор связанной реализации](symbols-0149.md#sym-148502)

<a id="sym-148518"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateVectorPropertyStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 61 · prototype

```
TTuple<FGuid,FConcertReplicationStream> UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::CreateVectorPropertyStream(const UTestReflectionObject & TestObject,FConcertObjectReplicationSettings DefaultFrequencySettings={ EConcertObjectReplicationMode::Realtime } )
```

[Разбор связанной реализации](symbols-0149.md#sym-148503)

<a id="sym-148519"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::GetPropertySelection

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 66 · prototype

```
FConcertPropertySelection & UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::GetPropertySelection(FConcertReplicationStream & Stream,const UTestReflectionObject & TestObject)
```

[Разбор связанной реализации](symbols-0149.md#sym-148504)

<a id="sym-148520"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 68 · prototype

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddFloatProperty(FConcertPropertySelection & PropertySelection)
```

[Разбор связанной реализации](symbols-0149.md#sym-148505)

<a id="sym-148521"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddVectorProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 69 · prototype

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::AddVectorProperty(FConcertPropertySelection & PropertySelection)
```

[Разбор связанной реализации](symbols-0149.md#sym-148506)

<a id="sym-148522"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ChangeStreamForSenderClientAndValidate

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 72 · prototype

```
TFuture<FConcertReplication_ChangeStream_Response> UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ChangeStreamForSenderClientAndValidate(const FString & InTestName,const FConcertReplication_ChangeStream_Request & Request,const TArray<FConcertBaseStreamInfo> & ExpectedStreams,EChangeStreamValidation ValidationFlags=EChangeStreamValidation::TestWasHandled|EChangeStreamValidation::TestResponseSuccess)
```

[Разбор связанной реализации](symbols-0149.md#sym-148507)

Комментарий исходника

```
Sends a ChangeStream request and validates that ExpectedStreams is equal to the registered streams.
```

<a id="sym-148523"></a>

## UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ChangeStreamsTestBase.h, строка 78 · prototype

```
void UE::ConcertSyncTests::Replication::FChangeStreamsTestBase::ValidateSenderClientStreams(const FString & InTestName,const TArray<FConcertBaseStreamInfo> & ExpectedStreams)
```

[Разбор связанной реализации](symbols-0149.md#sym-148509)

<a id="sym-148524"></a>

## UE::ConcertSyncTests::Replication::FClientEventRecorder::FClientEventRecorder

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ClientEventRecorder.h, строка 30 · function

```
UE::ConcertSyncTests::Replication::FClientEventRecorder::FClientEventRecorder(IConcertClientReplicationManager & ReplicationManager UE_LIFETIMEBOUND)
```

Границы Ctags · строки 30–41

```
33 Вызывает ReplicationManager.OnPreStreamsChanged().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PreStreamChange)
34 Вызывает ReplicationManager.OnPostStreamsChanged().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PostStreamChange)
35 Вызывает ReplicationManager.OnPreAuthorityChanged().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PreAuthorityChange)
36 Вызывает ReplicationManager.OnPostAuthorityChanged().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PostAuthorityChange)
37 Вызывает ReplicationManager.OnPreSyncControlChanged().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PreSyncControlChange)
38 Вызывает ReplicationManager.OnPostSyncControlChanged().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PostSyncControlChange)
39 Вызывает ReplicationManager.OnPreRemoteEditApplied().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PreRemoteEditApplied)
40 Вызывает ReplicationManager.OnPostRemoteEditApplied().AddRaw(this, &FClientEventRecorder::HandleEvent, EEventType::PostRemoteEditApplied)
```

<a id="sym-148525"></a>

## UE::ConcertSyncTests::Replication::FClientEventRecorder::~FClientEventRecorder

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ClientEventRecorder.h, строка 42 · function

```
UE::ConcertSyncTests::Replication::FClientEventRecorder::~FClientEventRecorder()
```

AST · строки 42–52

```
44 Вызывает ReplicationManager.OnPreStreamsChanged().RemoveAll(this)
45 Вызывает ReplicationManager.OnPostStreamsChanged().RemoveAll(this)
46 Вызывает ReplicationManager.OnPreAuthorityChanged().RemoveAll(this)
47 Вызывает ReplicationManager.OnPostAuthorityChanged().RemoveAll(this)
48 Вызывает ReplicationManager.OnPreSyncControlChanged().RemoveAll(this)
49 Вызывает ReplicationManager.OnPostSyncControlChanged().RemoveAll(this)
50 Вызывает ReplicationManager.OnPreRemoteEditApplied().RemoveAll(this)
51 Вызывает ReplicationManager.OnPostRemoteEditApplied().RemoveAll(this)
```

<a id="sym-148526"></a>

## UE::ConcertSyncTests::Replication::FClientEventRecorder::GetEventOrder

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ClientEventRecorder.h, строка 54 · function

```
const TArray<EEventType> & UE::ConcertSyncTests::Replication::FClientEventRecorder::GetEventOrder() const
```

Границы Ctags · строки 54–54

```
54 Возвращает EventOrder
```

<a id="sym-148527"></a>

## UE::ConcertSyncTests::Replication::FClientEventRecorder::Clear

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ClientEventRecorder.h, строка 55 · function

```
void UE::ConcertSyncTests::Replication::FClientEventRecorder::Clear()
```

Передаёт управление EventOrder.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает EventOrder.Empty()
```

<a id="sym-148528"></a>

## UE::ConcertSyncTests::Replication::FClientEventRecorder::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ClientEventRecorder.h, строка 59 · function

```
void UE::ConcertSyncTests::Replication::FClientEventRecorder::HandleEvent(const EEventType EventType)
```

Передаёт управление EventOrder.Add с аргументами EventType. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает EventOrder.Add(EventType)
```

<a id="sym-148529"></a>

## UE::ConcertSyncTests::Replication::FClientEventRecorder::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ClientEventRecorder.h, строка 60 · function

```
void UE::ConcertSyncTests::Replication::FClientEventRecorder::HandleEvent(const ConcertSyncClient::Replication::FRemoteEditEvent &,const EEventType EventType)
```

Передаёт управление EventOrder.Add с аргументами EventType. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает EventOrder.Add(EventType)
```

<a id="sym-148530"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::InjectAvailableObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 21 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::InjectAvailableObject(UObject & Object)
```

AST · строки 21–25

```
23 Вызывает AvailableObjects.Add(&Object)
24 Вызывает OnObjectDiscoveredDelegate.Broadcast(Object)
```

<a id="sym-148531"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::HideObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 26 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::HideObject(UObject & Object)
```

AST · строки 26–30

```
28 Вызывает AvailableObjects.Remove(&Object)
29 Вызывает OnObjectRemovedDelegate.Broadcast(&Object)
```

<a id="sym-148532"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::PushTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 32 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::PushTrackedObjects(TArrayView<const FSoftObjectPath> InTrackedObjects)
```

AST · строки 32–47

```
34 Перебор — for (const FSoftObjectPath& Path : InTrackedObjects)
36   Вызывает TrackedObjects.Add(Path)
38   Объявляет — UObject** AvailableObject = AvailableObjects.FindByPredicate([&Path](UObject* Object) { return Path == Object; });
42   Если (AvailableObject)
44     Вызывает OnObjectDiscoveredDelegate.Broadcast(**AvailableObject)
```

<a id="sym-148533"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::PushTrackedObjects::__anonf718c02a0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 39 · function

```
UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::PushTrackedObjects::__anonf718c02a0102(UObject* Object)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [&Path]
40 Возвращает Path == Object
```

<a id="sym-148534"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::PopTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 49 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::PopTrackedObjects(TArrayView<const FSoftObjectPath> InTrackedObjects)
```

AST · строки 49–55

```
51 Перебор — for (const FSoftObjectPath& Path : InTrackedObjects)
53   Вызывает TrackedObjects.RemoveSingle(Path)
```

<a id="sym-148535"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::IsObjectAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 57 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::IsObjectAvailable(const FSoftObjectPath & Path)
```

AST · строки 57–57

```
57 Возвращает Algo::AnyOf(AvailableObjects, [&Path](UObject* Object){ return Path == Object; })
```

<a id="sym-148536"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::IsObjectAvailable::__anonf718c02a0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 57 · function

```
UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::IsObjectAvailable::__anonf718c02a0202(UObject* Object)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [&Path]
57 Возвращает Path == Object
```

<a id="sym-148537"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::FindObjectIfAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 58 · function

```
UObject * UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::FindObjectIfAvailable(const FSoftObjectPath & Path)
```

AST · строки 58–68

```
60 Перебор — for (UObject* Object : AvailableObjects)
62   Если (Path == Object)
64     Возвращает Object
67 Возвращает nullptr
```

<a id="sym-148538"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::OnObjectDiscovered

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 70 · function

```
FConcertClientReplicationBridgeObjectEvent & UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::OnObjectDiscovered()
```

Границы Ctags · строки 70–70

```
70 Возвращает OnObjectDiscoveredDelegate
```

<a id="sym-148539"></a>

## UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::OnObjectHidden

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ConcertClientReplicationBridgeMock.h, строка 71 · function

```
FConcertClientReplicationBridgeObjectPathEvent & UE::ConcertSyncTests::Replication::FConcertClientReplicationBridgeMock::OnObjectHidden()
```

Границы Ctags · строки 71–71

```
71 Возвращает OnObjectRemovedDelegate
```

<a id="sym-148540"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::ProduceReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceCallInterceptorMock.h, строка 40 · function

```
TOptional<int64> UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::ProduceReplicationActivity(const FGuid & EndpointId,const FConcertSyncReplicationEvent & EventData)
```

AST · строки 40–67

```
42 Выбор ветви — switch (EventData.ActivityType)
44   Ветка EConcertSyncReplicationActivityType::LeaveReplication
46     Объявляет — FConcertSyncReplicationPayload_LeaveReplication Data;
47     Объявляет — const bool bSuccess = EventData.GetPayload(Data);
48     Вызывает ensure(bSuccess)
50     Записывает в LastCall_ProduceClientLeaveReplicationActivity значение MakeTuple(EndpointId, Data)
51     Возвращает ReturnResult_ProduceClientLeaveReplicationActivity
53   Ветка EConcertSyncReplicationActivityType::Mute
55     Объявляет — FConcertSyncReplicationPayload_Mute Data;
56     Объявляет — const bool bSuccess = EventData.GetPayload(Data);
57     Вызывает ensure(bSuccess)
59     Записывает в LastCall_ProduceClientMuteReplicationActivity значение MakeTuple(EndpointId, Data)
60     Возвращает ReturnResult_ProduceClientMuteReplicationActivity
63   Ветка EConcertSyncReplicationActivityType::None
63     Операция — [[fallthrough]];
64   Ветка EConcertSyncReplicationActivityType::Count
64     Операция — [[fallthrough]];
65   Ветка default
65     Вызывает ensure(false)
65     Возвращает {}
```

<a id="sym-148541"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::GetLastReplicationActivityByClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceCallInterceptorMock.h, строка 69 · function

```
bool UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::GetLastReplicationActivityByClient(const FConcertSessionClientInfo & InClientInfo,EConcertSyncReplicationActivityType ActivityType,FConcertSyncReplicationActivity & OutActivity) const
```

AST · строки 69–78

```
71 Записывает в LastCall_GetLastReplicationActivityByClient значение MakeTuple(InClientInfo)
72 Если (const FConcertSyncReplicationActivity* Result = ReturnResult_GetLastReplicationActivityByClient.Find(ActivityType))
74   Записывает в OutActivity значение *Result
75   Возвращает true
77 Возвращает false
```

<a id="sym-148542"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::GetReplicationEventById

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceCallInterceptorMock.h, строка 80 · function

```
bool UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::GetReplicationEventById(const int64 ActivityId,FConcertSyncReplicationEvent & OutEvent) const
```

AST · строки 80–88

```
82 Записывает в LastCall_GetLeaveReplicationActivityById значение MakeTuple(ActivityId)
83 Если (ReturnResult_GetReplicationEventById)
85   Записывает в OutEvent значение *ReturnResult_GetReplicationEventById
87 Возвращает ReturnResult_GetReplicationEventById.IsSet()
```

<a id="sym-148543"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::EnumerateReplicationActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceCallInterceptorMock.h, строка 90 · function

```
void UE::ConcertSyncTests::Replication::FReplicationWorkspaceCallInterceptorMock::EnumerateReplicationActivities(TFunctionRef<EBreakBehavior (const FConcertSyncReplicationActivity & Activity)> Callback) const
```

AST · строки 90–104

```
92 Если (!ReturnResult_EnumerateActivities)
94   Завершает вызов без значения
97 Перебор — for (const FConcertSyncReplicationActivity& Activity : *ReturnResult_EnumerateActivities)
99   Если (Callback(Activity) == EBreakBehavior::Break)
101     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-148544"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::ProduceReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceEmptyMock.h, строка 15 · function

```
TOptional<int64> UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::ProduceReplicationActivity(const FGuid & EndpointId,const FConcertSyncReplicationEvent & EventData)
```

AST · строки 15–15

```
15 Возвращает {}
```

<a id="sym-148545"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::GetLastReplicationActivityByClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceEmptyMock.h, строка 16 · function

```
bool UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::GetLastReplicationActivityByClient(const FConcertSessionClientInfo & InClientInfo,EConcertSyncReplicationActivityType ActivityType,FConcertSyncReplicationActivity & OutActivity) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-148546"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::GetReplicationEventById

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceEmptyMock.h, строка 17 · function

```
bool UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::GetReplicationEventById(const int64 ActivityId,FConcertSyncReplicationEvent & OutEvent) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-148547"></a>

## UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::EnumerateReplicationActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Mocks/ReplicationWorkspaceEmptyMock.h, строка 18 · function

```
void UE::ConcertSyncTests::Replication::FReplicationWorkspaceEmptyMock::EnumerateReplicationActivities(TFunctionRef<EBreakBehavior (const FConcertSyncReplicationActivity & Activity)> Callback) const
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-148548"></a>

## UE::ConcertSyncTests::Replication::FReplicatedTestWorld::FReplicatedTestWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ReplicatedTestWorld.h, строка 21 · function

```
UE::ConcertSyncTests::Replication::FReplicatedTestWorld::FReplicatedTestWorld()
```

AST · строки 21–28

```
22 Инициализирует — : PreviewScene(FPreviewScene::ConstructionValues() .SetTransactional(false) .SetCreateDefaultLighting(false) .ShouldSimulatePhysics(false) .SetCreatePhysicsScene(false) )
28 Пустое тело функции.
```

<a id="sym-148549"></a>

## UE::ConcertSyncTests::Replication::FReplicatedTestWorld::SpawnActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ReplicatedTestWorld.h, строка 31 · function

```
TActor * UE::ConcertSyncTests::Replication::FReplicatedTestWorld::SpawnActor(FName Name,FString Label)
```

AST · строки 31–39

```
33 Объявляет — FActorSpawnParameters Params;
34 Записывает в Params.Name значение Name
35 Записывает в Params.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Required_ErrorAndReturnNull
36 Объявляет — TActor* Actor = PreviewScene.GetWorld()->SpawnActor<TActor>(Params);
37 Вызывает Actor->SetActorLabel(Label)
38 Возвращает Actor
```

<a id="sym-148550"></a>

## UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ReplicatedTestWorld.h, строка 41 · function

```
void UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperty(const UObject * Object,FName RootPropertyName)
```

AST · строки 41–44

```
43 Вызывает AddReplicatedProperties(Object, { FConcertPropertyChain::CreateFromPath(*Object->GetClass(), { RootPropertyName }) })
```

<a id="sym-148551"></a>

## UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ReplicatedTestWorld.h, строка 45 · function

```
void UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperties(const UObject * Object,const TArray<TOptional<FConcertPropertyChain>> & Properties)
```

AST · строки 45–60

```
47 Объявляет — const bool bHasInvalid = Algo::AnyOf(Properties, [](const TOptional<FConcertPropertyChain>& Property){ return !Property.IsSet(); });
48 Если (bHasInvalid)
50   Вызывает UE_LOGF(LogConcert, Error, "Did not resolve property")
51   Завершает вызов без значения
54 Объявляет — FConcertReplicatedObjectInfo& ObjectInfo = ReplicationMap.ReplicatedObjects.FindOrAdd( Object, { .ClassPath = Object->GetClass() } );
57 Вызывает Algo::Transform(Properties, ObjectInfo.PropertySelection.ReplicatedProperties, [](const TOptional<FConcertPropertyChain>& Property){ return *Property; } )
```

<a id="sym-148552"></a>

## UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperties::__anon88d85a110102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ReplicatedTestWorld.h, строка 47 · function

```
UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperties::__anon88d85a110102(const TOptional<FConcertPropertyChain>& Property)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает !Property.IsSet()
```

<a id="sym-148553"></a>

## UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperties::__anon88d85a110202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ReplicatedTestWorld.h, строка 58 · function

```
UE::ConcertSyncTests::Replication::FReplicatedTestWorld::AddReplicatedProperties::__anon88d85a110202(const TOptional<FConcertPropertyChain>& Property)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает *Property
```

<a id="sym-148554"></a>

## UE::ConcertSyncTests::Replication::TestReplicatesOnlyProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/ReplicatedTestWorld.h, строка 63 · function

```
void UE::ConcertSyncTests::Replication::TestReplicatesOnlyProperty(const FConcertObjectReplicationMap & Map,const UObject * Object,FName PropertyName,FAutomationTestBase & Test)
```

AST · строки 63–87

```
65 Объявляет — const FConcertReplicatedObjectInfo* ActorData = Map.ReplicatedObjects.Find(Object);
66 Если (ActorData)
68   Вызывает Test.TestEqual(FString::Printf(TEXT("Class (%s)"), *Object->GetPathName()), ActorData->ClassPath, FSoftClassPath(Object->GetClass()) )
71   Объявляет — const TSet<FConcertPropertyChain>& Properties = ActorData->PropertySelection.ReplicatedProperties;
72   Если (Properties.Num() != 1)
74     Вызывает Test.AddError(TEXT("Expected exactly 1 property"))
76   Иначе
78     Объявляет — const FConcertPropertyChain& Property = *Properties.CreateConstIterator();
79     Вызывает Test.TestEqual(TEXT("Root name"), Property.GetRootProperty(), PropertyName)
80     Вызывает Test.TestEqual(TEXT("Path length"), Property.GetPathToProperty().Num(), 1)
83 Иначе
85   Вызывает Test.AddError(FString::Printf(TEXT("Property %s is not replicated for %s"), *PropertyName.ToString(), *Object->GetPathName()))
```

<a id="sym-148555"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveGenericTestBase::FSendReceiveGenericTestBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveGenericStreamTestBase.h, строка 27 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveGenericTestBase::FSendReceiveGenericTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 27–29

```
28 Инициализирует — : FSendReceiveTestBase(InName, bInComplexTask)
29 Пустое тело функции.
```

<a id="sym-148556"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveGenericTestBase::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveGenericStreamTestBase.h, строка 37 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveGenericTestBase::CreateSenderArgs()
```

AST · строки 37–37

```
37 Возвращает SenderArgs
```

<a id="sym-148557"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveGenericTestBase::CreateReceiverArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveGenericStreamTestBase.h, строка 38 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveGenericTestBase::CreateReceiverArgs()
```

AST · строки 38–38

```
38 Возвращает ReceiverArgs
```

<a id="sym-148558"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 19 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateSenderArgs()
```

Возвращает результат CreateHandshakeArgsFrom с аргументами *TestObject, SenderStreamId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает CreateHandshakeArgsFrom(*TestObject, SenderStreamId)
```

<a id="sym-148559"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateReceiverArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 24 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateReceiverArgs()
```

AST · строки 24–29

```
26 Объявляет — ConcertSyncClient::Replication::FJoinReplicatedSessionArgs ReceiverJoinArgs;
28 Возвращает ReceiverJoinArgs
```

<a id="sym-148560"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetUpClientAndServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 31 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetUpClientAndServer(ESendReceiveTestFlags Flags)
```

AST · строки 31–41

```
34 Записывает в TestObject значение NewObject<UTestReflectionObject>(GetTransientPackage())
36 Вызывает FSendReceiveTestBase::SetUpClientAndServer(Flags)
39 Вызывает BridgeMock_Sender->InjectAvailableObject(*TestObject)
40 Вызывает BridgeMock_Receiver->InjectAvailableObject(*TestObject)
```

<a id="sym-148561"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 43 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver(TFunctionRef<FReceiveReplicationEventSignature> OnServerReceive,TFunctionRef<FReceiveReplicationEventSignature> OnReceiverClientReceive,EPropertyTestFlags PropertyFlags)
```

AST · строки 43–96

```
49 Объявляет — auto TestReplicationData_Server = [this, OnServerReceive](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { const TSet<FGuid> SenderStreamIds = GetSenderStreamIds(); TestEqual(TEXT("Server received right number of streams"), Event.Streams.Num(), SenderStreamIds.Num()); for (int32 i = 0; i < Event.Streams.Num(); ++i) { TestEqual(TEXT("Server received 1 object"), Event.Streams[i].ReplicatedObjects.Num() , 1); TestTrue(TEXT("Server received from correct stream"), SenderStreamIds.Contains(Event.Streams[i].StreamId)); const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject; TestEqual(TEXT("Server's received object has correct path"), ObjectPath, FSoftObjectPath(TestObject)); } OnServerReceive(Context, Event); };
62 Объявляет — auto TestReplicationData_Client_Receiver = [this, OnReceiverClientReceive](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { const TSet<FGuid> SenderStreamIds = GetSenderStreamIds(); TestEqual(TEXT("Client 2 received right number of streams"), Event.Streams.Num(), SenderStreamIds.Num()); for (int32 i = 0; i < Event.Streams.Num(); ++i) { TestEqual(TEXT("Client 2 received 1 object"), Event.Streams[i].ReplicatedObjects.Num() , 1); TestTrue(TEXT("Client 2 received from correct stream"), SenderStreamIds.Contains(Event.Streams[i].StreamId)); const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject; TestEqual(TEXT("Client 2's received object has correct path"), ObjectPath, FSoftObjectPath(TestObject)); } OnReceiverClientReceive(Context, Event); };
75 Объявляет — const FDelegateHandle ServerHandle = ServerSession->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Server);
76 Объявляет — const FDelegateHandle ClientHandle = Client_Receiver->ClientSessionMock->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Client_Receiver);
82 Вызывает SetTestValues(*TestObject, PropertyFlags)
83 Вызывает TickClient(Client_Sender)
86 Вызывает TickServer()
89 Вызывает SetDifferentValues(*TestObject, PropertyFlags)
90 Вызывает TickClient(Client_Receiver)
92 Вызывает ServerSession->UnregisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(ServerHandle)
93 Вызывает Client_Receiver->ClientSessionMock->UnregisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(ClientHandle)
```

<a id="sym-148562"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver::__anona80b5f260102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 50 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver::__anona80b5f260102(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 50–61

```
49 Захват лямбды — [this, OnServerReceive]
51 Объявляет — const TSet<FGuid> SenderStreamIds = GetSenderStreamIds();
52 Вызывает TestEqual(TEXT("Server received right number of streams"), Event.Streams.Num(), SenderStreamIds.Num())
53 Цикл — for (int32 i = 0; i < Event.Streams.Num(); ++i)
55   Вызывает TestEqual(TEXT("Server received 1 object"), Event.Streams[i].ReplicatedObjects.Num() , 1)
56   Вызывает TestTrue(TEXT("Server received from correct stream"), SenderStreamIds.Contains(Event.Streams[i].StreamId))
57   Объявляет — const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject;
58   Вызывает TestEqual(TEXT("Server's received object has correct path"), ObjectPath, FSoftObjectPath(TestObject))
60 Вызывает OnServerReceive(Context, Event)
```

<a id="sym-148563"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver::__anona80b5f260202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 63 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver::__anona80b5f260202(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 63–74

```
62 Захват лямбды — [this, OnReceiverClientReceive]
64 Объявляет — const TSet<FGuid> SenderStreamIds = GetSenderStreamIds();
65 Вызывает TestEqual(TEXT("Client 2 received right number of streams"), Event.Streams.Num(), SenderStreamIds.Num())
66 Цикл — for (int32 i = 0; i < Event.Streams.Num(); ++i)
68   Вызывает TestEqual(TEXT("Client 2 received 1 object"), Event.Streams[i].ReplicatedObjects.Num() , 1)
69   Вызывает TestTrue(TEXT("Client 2 received from correct stream"), SenderStreamIds.Contains(Event.Streams[i].StreamId))
70   Объявляет — const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject;
71   Вызывает TestEqual(TEXT("Client 2's received object has correct path"), ObjectPath, FSoftObjectPath(TestObject))
73 Вызывает OnReceiverClientReceive(Context, Event)
```

<a id="sym-148564"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetTestValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 98 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetTestValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags)
```

AST · строки 98–109

```
100 Объявляет — const bool bSendCDOValues = EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::SendCDOValues);
101 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Float))
103   Записывает в Object.Float значение bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Float : SentFloat
105 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Vector))
107   Записывает в Object.Vector значение bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Vector : SentVector
```

<a id="sym-148565"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetDifferentValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 111 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetDifferentValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags)
```

AST · строки 111–121

```
113 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Float))
115   Записывает в Object.Float значение DifferentFloat
117 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Vector))
119   Записывает в Object.Vector значение DifferentVector
```

<a id="sym-148566"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualTestValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 123 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualTestValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags)
```

AST · строки 123–136

```
125 Объявляет — const bool bSendCDOValues = EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::SendCDOValues);
126 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Float))
128   Объявляет — const float ExpectedValue = bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Float : SentFloat;
129   Вызывает TestEqual(TEXT("Float"), Object.Float, ExpectedValue)
131 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Vector))
133   Объявляет — const FVector ExpectedValue = bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Vector : SentVector;
134   Вызывает TestEqual(TEXT("Vector"), Object.Vector, ExpectedValue)
```

<a id="sym-148567"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualDifferentValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.cpp, строка 138 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualDifferentValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags)
```

AST · строки 138–148

```
140 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Float))
142   Вызывает TestEqual(TEXT("Float"), Object.Float, DifferentFloat)
144 Если (EnumHasAnyFlags(PropertyFlags, EPropertyTestFlags::Vector))
146   Вызывает TestEqual(TEXT("Vector"), Object.Vector, DifferentVector)
```

<a id="sym-148568"></a>

## UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 33 · prototype

```
UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS(EPropertyTestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-148569"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::FSendReceiveObjectTestBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 43 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::FSendReceiveObjectTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 43–45

```
44 Инициализирует — : FSendReceiveTestBase(InName, bInComplexTask)
45 Пустое тело функции.
```

<a id="sym-148570"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 57 · prototype

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateSenderArgs()
```

[Разбор связанной реализации](symbols-0149.md#sym-148558)

Комментарий исходника

```
~ Begin FSendReceiveTestBase Interface
```

<a id="sym-148571"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateReceiverArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 58 · prototype

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::CreateReceiverArgs()
```

[Разбор связанной реализации](symbols-0149.md#sym-148559)

<a id="sym-148572"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetUpClientAndServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 59 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetUpClientAndServer(ESendReceiveTestFlags Flags=ESendReceiveTestFlags::None)
```

[Разбор связанной реализации](symbols-0149.md#sym-148560)

<a id="sym-148573"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::__anonda4e86cb0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 67 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::__anonda4e86cb0102(auto&, auto&)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Пустое тело функции.
```

<a id="sym-148574"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::__anonda4e86cb0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 68 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::__anonda4e86cb0202(auto&, auto&)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Пустое тело функции.
```

<a id="sym-148575"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 66 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SimulateSendObjectToReceiver(TFunctionRef<FReceiveReplicationEventSignature> OnServerReceive=[](auto &,auto &){},TFunctionRef<FReceiveReplicationEventSignature> OnReceiverClientReceive=[](auto &,auto &){},EPropertyTestFlags PropertyFlags=EPropertyTestFlags::All)
```

[Разбор связанной реализации](symbols-0149.md#sym-148561)

Комментарий исходника

```
Sets test values on TestObject and sends it to the receiver.
If the data arrived, bHasServerReceivedData and bHasClientReceivedData are true.
```

<a id="sym-148576"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetTestValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 73 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetTestValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags=EPropertyTestFlags::All)
```

[Разбор связанной реализации](symbols-0149.md#sym-148564)

Комментарий исходника

```
Sets the specified properties to its test values
```

<a id="sym-148577"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetDifferentValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 75 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::SetDifferentValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags=EPropertyTestFlags::All)
```

[Разбор связанной реализации](symbols-0149.md#sym-148565)

Комментарий исходника

```
Sets the specified properties to values different from the test values
```

<a id="sym-148578"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualTestValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 78 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualTestValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags=EPropertyTestFlags::All)
```

[Разбор связанной реализации](symbols-0149.md#sym-148566)

Комментарий исходника

```
Tests that the specified properties are equal to their test values
```

<a id="sym-148579"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualDifferentValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 80 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::TestEqualDifferentValues(UTestReflectionObject & Object,EPropertyTestFlags PropertyFlags=EPropertyTestFlags::All)
```

[Разбор связанной реализации](symbols-0149.md#sym-148567)

Комментарий исходника

```
Tests that the specified properties are equal to the values different from the test values (i.e. the values SetDifferentValues sets).
```

<a id="sym-148580"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::GetSenderStreamIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveObjectTestBase.h, строка 90 · function

```
TSet<FGuid> UE::ConcertSyncTests::Replication::FSendReceiveObjectTestBase::GetSenderStreamIds() const
```

AST · строки 90–90

```
90 Возвращает { SenderStreamId }
```

<a id="sym-148581"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::FSendReceiveTestBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 21 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::FSendReceiveTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 21–23

```
22 Инициализирует — : FConcertClientServerCommunicationTest(InName, bInComplexTask)
23 Пустое тело функции.
```

<a id="sym-148582"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateHandshakeArgsFrom

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 25 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateHandshakeArgsFrom(const UObject & Object,const FGuid & SenderStreamId,EConcertObjectReplicationMode ReplicationMode,uint8 ReplicationRate)
```

AST · строки 25–47

```
32 Объявляет — ConcertSyncClient::Replication::FJoinReplicatedSessionArgs SenderJoinArgs;
34 Объявляет — FConcertReplicatedObjectInfo ReplicatedObjectInfo { Object.GetClass() };
35 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(*Object.GetClass(), [&ReplicatedObjectInfo](FConcertPropertyChain&& Chain) { ReplicatedObjectInfo.PropertySelection.ReplicatedProperties.Emplace(MoveTemp(Chain)); return EBreakBehavior::Continue; })
41 Объявляет — FConcertReplicationStream SendingStream;
42 Записывает в SendingStream.BaseDescription.Identifier значение SenderStreamId
43 Вызывает SendingStream.BaseDescription.ReplicationMap.ReplicatedObjects.Add(&Object, ReplicatedObjectInfo)
44 Записывает в SendingStream.BaseDescription.FrequencySettings.Defaults значение { ReplicationMode, ReplicationRate }
45 Вызывает SenderJoinArgs.Streams.Add(SendingStream)
46 Возвращает SenderJoinArgs
```

<a id="sym-148583"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateHandshakeArgsFrom::__anon5857384f0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 36 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateHandshakeArgsFrom::__anon5857384f0102(FConcertPropertyChain&& Chain)
```

Лямбда AST · строки 36–39

```
35 Захват лямбды — [&ReplicatedObjectInfo]
37 Вызывает ReplicatedObjectInfo.PropertySelection.ReplicatedProperties.Emplace(MoveTemp(Chain))
38 Возвращает EBreakBehavior::Continue
```

<a id="sym-148584"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 49 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer(ESendReceiveTestFlags Flags)
```

AST · строки 49–105

```
52 Вызывает InitServer()
53 Записывает в ServerSession значение GetServerSessionMock()
54 Записывает в ServerReplicationManager значение ConcertSyncServer::TestInterface::CreateServerReplicationManager(ServerSession.ToSharedRef(), WorkspaceMock)
56 Записывает в Client_Receiver значение &ConnectClient()
57 Если (EnumHasAnyFlags(Flags, ESendReceiveTestFlags::UseRealReplicationBridge))
59   Записывает в BridgeUsed_Receiver значение ConcertSyncClient::TestInterface::CreateClientReplicationBridge()
61 Иначе
63   Записывает в BridgeMock_Receiver значение MakeShared<FConcertClientReplicationBridgeMock>()
64   Записывает в BridgeUsed_Receiver значение BridgeMock_Receiver
66 Записывает в ClientReplicationManager_Receiver значение ConcertSyncClient::TestInterface::CreateClientReplicationManager(Client_Receiver->ClientSessionMock, *BridgeUsed_Receiver.Get())
69 Записывает в Client_Sender значение &ConnectClient()
70 Если (EnumHasAnyFlags(Flags, ESendReceiveTestFlags::UseRealReplicationBridge))
72   Записывает в BridgeUsed_Sender значение ConcertSyncClient::TestInterface::CreateClientReplicationBridge()
74 Иначе
76   Записывает в BridgeMock_Sender значение MakeShared<FConcertClientReplicationBridgeMock>()
77   Записывает в BridgeUsed_Sender значение BridgeMock_Sender
79 Записывает в ClientReplicationManager_Sender значение ConcertSyncClient::TestInterface::CreateClientReplicationManager(Client_Sender->ClientSessionMock, *BridgeUsed_Sender.Get())
83 Вызывает ClientReplicationManager_Sender->JoinReplicationSession(CreateSenderArgs()) .Next([this](const ConcertSyncClient::Replication::FJoinReplicatedSessionResult& Result){ TestTrue(TEXT("Sender joined"), Result.ErrorCode == EJoinReplicationErrorCode::Success); })
88 Вызывает ClientReplicationManager_Receiver->JoinReplicationSession(CreateReceiverArgs()) .Next([this](const ConcertSyncClient::Replication::FJoinReplicatedSessionResult& Result){ TestTrue(TEXT("Receiver joined"), Result.ErrorCode == EJoinReplicationErrorCode::Success); })
93 Объявляет — auto TestReplicationData_Server = [&](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { TestEqual(TEXT("Only sender is supposed to send data!"), Context.SourceEndpointId, Client_Sender->ClientSessionMock->GetSessionClientEndpointId()); };
97 Объявляет — auto TestReplicationData_Client_Sender = [&](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { // There was a bug where client would receive its own data... AddError(TEXT("Sender was not supposed to receive data!")); };
103 Вызывает ServerSession->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Server)
104 Вызывает Client_Sender->ClientSessionMock->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Client_Sender)
```

<a id="sym-148585"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 84 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0202(const ConcertSyncClient::Replication::FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Вызывает TestTrue(TEXT("Sender joined"), Result.ErrorCode == EJoinReplicationErrorCode::Success)
```

<a id="sym-148586"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 89 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0302(const ConcertSyncClient::Replication::FJoinReplicatedSessionResult& Result)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Вызывает TestTrue(TEXT("Receiver joined"), Result.ErrorCode == EJoinReplicationErrorCode::Success)
```

<a id="sym-148587"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 94 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0402(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&]
95 Вызывает TestEqual(TEXT("Only sender is supposed to send data!"), Context.SourceEndpointId, Client_Sender->ClientSessionMock->GetSessionClientEndpointId())
```

<a id="sym-148588"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 98 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer::__anon5857384f0502(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [&]
100 Вызывает AddError(TEXT("Sender was not supposed to receive data!"))
```

<a id="sym-148589"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 107 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver(TFunctionRef<FReceiveReplicationEventSignature> OnServerReceive,TFunctionRef<FReceiveReplicationEventSignature> OnReceiverClientReceive)
```

AST · строки 107–132

```
112 Объявляет — auto TestReplicationData_Server = [this, OnServerReceive](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { OnServerReceive(Context, Event); };
116 Объявляет — auto TestReplicationData_Client_Receiver = [this, OnReceiverClientReceive](const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event) { OnReceiverClientReceive(Context, Event); };
120 Объявляет — const FDelegateHandle ServerHandle = ServerSession->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Server);
121 Объявляет — const FDelegateHandle ClientHandle = Client_Receiver->ClientSessionMock->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Client_Receiver);
124 Вызывает TickClient(Client_Sender)
126 Вызывает TickServer()
128 Вызывает TickClient(Client_Receiver)
130 Вызывает ServerSession->UnregisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(ServerHandle)
131 Вызывает Client_Receiver->ClientSessionMock->UnregisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(ClientHandle)
```

<a id="sym-148590"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver::__anon5857384f0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 113 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver::__anon5857384f0602(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this, OnServerReceive]
114 Вызывает OnServerReceive(Context, Event)
```

<a id="sym-148591"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver::__anon5857384f0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 117 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver::__anon5857384f0702(const FConcertSessionContext& Context, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this, OnReceiverClientReceive]
118 Вызывает OnReceiverClientReceive(Context, Event)
```

<a id="sym-148592"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 134 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickClient(FClientInfo * Client)
```

AST · строки 134–137

```
136 Вызывает Client->ClientSessionMock->OnTick().Broadcast(*Client->ClientSessionMock, FakeDeltaTime)
```

<a id="sym-148593"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 139 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickServer()
```

AST · строки 139–142

```
141 Вызывает ServerSession->OnTick().Broadcast(*ServerSession, FakeDeltaTime)
```

<a id="sym-148594"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CleanUpTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.cpp, строка 144 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CleanUpTest(FAutomationTestBase * AutomationTestBase)
```

AST · строки 144–159

```
146 Если (AutomationTestBase == this)
148   Вызывает ClientReplicationManager_Sender.Reset()
149   Вызывает BridgeMock_Sender.Reset()
150   Вызывает BridgeUsed_Sender.Reset()
151   Вызывает ClientReplicationManager_Receiver.Reset()
152   Вызывает BridgeMock_Receiver.Reset()
153   Вызывает BridgeUsed_Sender.Reset()
154   Вызывает ServerReplicationManager.Reset()
155   Вызывает ServerSession.Reset()
158 Вызывает FConcertClientServerCommunicationTest::CleanUpTest(AutomationTestBase)
```

<a id="sym-148595"></a>

## UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 36 · prototype

```
UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS(ESendReceiveTestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-148596"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::FSendReceiveTestBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 43 · prototype

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::FSendReceiveTestBase(const FString & InName,const bool bInComplexTask)
```

[Разбор связанной реализации](symbols-0149.md#sym-148581)

<a id="sym-148597"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateHandshakeArgsFrom

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 52 · prototype

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateHandshakeArgsFrom(const UObject & Object,const FGuid & SenderStreamId=FGuid::NewGuid (),EConcertObjectReplicationMode ReplicationMode=EConcertObjectReplicationMode::Realtime,uint8 ReplicationRate=30)
```

[Разбор связанной реализации](symbols-0149.md#sym-148582)

Комментарий исходника

```
Creates joining arguments containing a stream that will replicate a single object.
@param Object The object to replicate
@param SenderStreamId The ID of the new stream
@param ReplicationMode The replication mode for the object. Set to Realtime by default so tests need not handle latency (due to FConcertReplicatedObjectInfo::ReplicationRate).
@param ReplicationRate The replication rate for the object. Only used if ReplicationMode == EConcertObjectReplicationMode::SpecifiedRate
```

<a id="sym-148598"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 81 · prototype

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateSenderArgs()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-148599"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateReceiverArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 82 · prototype

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CreateReceiverArgs()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-148600"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 84 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SetUpClientAndServer(ESendReceiveTestFlags Flags=ESendReceiveTestFlags::None)
```

[Разбор связанной реализации](symbols-0149.md#sym-148584)

<a id="sym-148601"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::__anon045001b40102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 86 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::__anon045001b40102(auto&, auto&)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Пустое тело функции.
```

<a id="sym-148602"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::__anon045001b40202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 87 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveTestBase::__anon045001b40202(auto&, auto&)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Пустое тело функции.
```

<a id="sym-148603"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 85 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::SimulateSenderToReceiver(TFunctionRef<FReceiveReplicationEventSignature> OnServerReceive=[](auto &,auto &){},TFunctionRef<FReceiveReplicationEventSignature> OnReceiverClientReceive=[](auto &,auto &){})
```

[Разбор связанной реализации](symbols-0149.md#sym-148589)

<a id="sym-148604"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 90 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickClient(FClientInfo * Client)
```

[Разбор связанной реализации](symbols-0149.md#sym-148592)

<a id="sym-148605"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 91 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::TickServer()
```

[Разбор связанной реализации](symbols-0149.md#sym-148593)

<a id="sym-148606"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CleanUpTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveTestBase.h, строка 94 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveTestBase::CleanUpTest(FAutomationTestBase * AutomationTestBase)
```

[Разбор связанной реализации](symbols-0149.md#sym-148594)

Комментарий исходника

```
~ Begin FConcertClientServerCommunicationTest Interface
```

<a id="sym-148607"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SetupWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.cpp, строка 7 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SetupWorld()
```

AST · строки 7–13

```
9 Записывает в WorldManager значение MakeUnique<FPreviewScene>( FPreviewScene::ConstructionValues() .SetEditor(true) )
```

<a id="sym-148608"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::GetWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.cpp, строка 15 · function

```
UWorld * UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::GetWorld() const
```

AST · строки 15–20

```
17 Возвращает ensureMsgf(WorldManager.IsValid(), TEXT("Your test did not call InitWorld!")) ? WorldManager->GetWorld() : nullptr
```

<a id="sym-148609"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SimulateSenderToReceiverForWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.cpp, строка 22 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SimulateSenderToReceiverForWorld(TFunctionRef<void (UWorld & World)> SetTestValues,TFunctionRef<void (UWorld & World)> SetGarbageValues,TOptional<TFunctionRef<void (UWorld & World)>> TestValues)
```

AST · строки 22–48

```
24 Объявляет — UWorld* World = GetWorld();
25 Если (!ensureMsgf(World, TEXT("Your test did not call InitWorld!")))
27   Завершает вызов без значения
33 Вызывает SetTestValues(*World)
34 Вызывает TickClient(Client_Sender)
37 Вызывает TickServer()
40 Вызывает SetGarbageValues(*World)
41 Вызывает TickClient(Client_Receiver)
43 Если (TestValues)
45   Вызывает TestValues.GetValue()(*World)
```

<a id="sym-148610"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::CleanUpTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.cpp, строка 50 · function

```
void UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::CleanUpTest(FAutomationTestBase * AutomationTestBase)
```

AST · строки 50–54

```
52 Вызывает WorldManager.Reset()
53 Вызывает Super::CleanUpTest(AutomationTestBase)
```

<a id="sym-148611"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::FSendReceiveWorldTestBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.h, строка 22 · function

```
UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::FSendReceiveWorldTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 22–24

```
23 Инициализирует — : Super(InName, bInComplexTask)
24 Пустое тело функции.
```

<a id="sym-148612"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SetupWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.h, строка 27 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SetupWorld()
```

[Разбор связанной реализации](symbols-0149.md#sym-148607)

Комментарий исходника

```
Called by test when it is ready to initialize the world.
```

<a id="sym-148613"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::GetWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.h, строка 30 · prototype

```
UWorld * UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::GetWorld() const
```

[Разбор связанной реализации](symbols-0149.md#sym-148608)

Комментарий исходника

```
@return The test's world.
```

<a id="sym-148614"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SimulateSenderToReceiverForWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.h, строка 50 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::SimulateSenderToReceiverForWorld(TFunctionRef<void (UWorld & World)> SetTestValues,TFunctionRef<void (UWorld & World)> SetGarbageValues,TOptional<TFunctionRef<void (UWorld & World)>> TestValues={} )
```

[Разбор связанной реализации](symbols-0149.md#sym-148609)

Комментарий исходника

```
Simulates sending values from one world to the other.

This actually operates on the same UWorld instance so that FSoftObjectPaths continue working.
This is how to use this function:
1. Set up all your replicated objects
2. SetTestValues sets values on whatever world objects you want
3. This function reads said data and replicates it to the server
4. The server forwards it to the receiving client
5. SetGarbageValues sets values that are different from the test values
6. This function applies the replicated data thus overriding the garbage values (that is assuming replication worked as expected!)
7. This function executes TestValues if set so you can test whether the data was indeed replicated correctly.

@param SetTestValues Modifies values on replicated properties before it it sent from the sender client
@param SetGarbageValues Modifies values on replicated properties before the replicated data is applied on the receiving client
@param TestValues Optionally tests that the replicated data was applied correctly.
```

<a id="sym-148615"></a>

## UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::CleanUpTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/SendReceiveWorldTestBase.h, строка 62 · prototype

```
void UE::ConcertSyncTests::Replication::FSendReceiveWorldTestBase::CleanUpTest(FAutomationTestBase * AutomationTestBase)
```

[Разбор связанной реализации](symbols-0149.md#sym-148610)

Комментарий исходника

```
~ Begin FConcertClientServerCommunicationTest Interface
```

<a id="sym-148616"></a>

## UE::ConcertSyncTests::Replication::FClientEventCounter::ResetEventCount

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ClientEventCounter.h, строка 17 · function

```
void UE::ConcertSyncTests::Replication::FClientEventCounter::ResetEventCount()
```

AST · строки 17–23

```
19 Записывает в CallCount_PreAuthorityChanged значение 0
20 Записывает в CallCount_PostAuthorityChanged значение 0
21 Записывает в CallCount_PreStreamsChanged значение 0
22 Записывает в CallCount_PostStreamsChanged значение 0
```

<a id="sym-148617"></a>

## UE::ConcertSyncTests::Replication::FClientEventCounter::TestCount

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ClientEventCounter.h, строка 25 · function

```
void UE::ConcertSyncTests::Replication::FClientEventCounter::TestCount(FAutomationTestBase & Test,int32 ExpectedStreamCount,int32 ExpectedAuthorityCount) const
```

AST · строки 25–31

```
27 Вызывает Test.TestEqual(TEXT("PreAuthorityChanged"), CallCount_PreAuthorityChanged, ExpectedAuthorityCount)
28 Вызывает Test.TestEqual(TEXT("PostAuthorityChanged"), CallCount_PostAuthorityChanged, ExpectedAuthorityCount)
29 Вызывает Test.TestEqual(TEXT("PreStreamsChanged"), CallCount_PreStreamsChanged, ExpectedStreamCount)
30 Вызывает Test.TestEqual(TEXT("PostStreamsChanged"), CallCount_PostStreamsChanged, ExpectedStreamCount)
```

<a id="sym-148618"></a>

## UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ClientEventCounter.h, строка 33 · function

```
void UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe(const FReplicationClient & Client)
```

AST · строки 33–40

```
35 Вызывает Client.GetClientReplicationManager().OnPreAuthorityChanged().AddLambda([this]{ ++CallCount_PreAuthorityChanged; })
36 Вызывает Client.GetClientReplicationManager().OnPostAuthorityChanged().AddLambda([this]{ ++CallCount_PostAuthorityChanged; })
37 Вызывает Client.GetClientReplicationManager().OnPreStreamsChanged().AddLambda([this]{ ++CallCount_PreStreamsChanged; })
38 Вызывает Client.GetClientReplicationManager().OnPostStreamsChanged().AddLambda([this]{ ++CallCount_PostStreamsChanged; })
39 Вызывает ResetEventCount()
```

<a id="sym-148619"></a>

## UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ClientEventCounter.h, строка 35 · function

```
UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870102
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [this]
35 Операция — ++CallCount_PreAuthorityChanged
```

<a id="sym-148620"></a>

## UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ClientEventCounter.h, строка 36 · function

```
UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870202
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Операция — ++CallCount_PostAuthorityChanged
```

<a id="sym-148621"></a>

## UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ClientEventCounter.h, строка 37 · function

```
UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870302
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Операция — ++CallCount_PreStreamsChanged
```

<a id="sym-148622"></a>

## UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ClientEventCounter.h, строка 38 · function

```
UE::ConcertSyncTests::Replication::FClientEventCounter::Subscribe::__anonac4a7c870402
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [this]
38 Операция — ++CallCount_PostStreamsChanged
```

<a id="sym-148623"></a>

## UE::ConcertSyncTests::Replication::Private::TestName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 14 · function

```
FString UE::ConcertSyncTests::Replication::Private::TestName(const TCHAR * BaseName,const TCHAR * Context)
```

AST · строки 14–19

```
16 Возвращает Context ? FString::Printf(TEXT("%s: %s"), Context, BaseName) : BaseName
```

<a id="sym-148624"></a>

## UE::ConcertSyncTests::Replication::Private::TestName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 21 · function

```
FString UE::ConcertSyncTests::Replication::Private::TestName(const TCHAR * BaseName,const FObjectReplicationContext & Context)
```

Возвращает результат TestName с аргументами BaseName, Context.ContextName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TestName(BaseName, Context.ContextName)
```

<a id="sym-148625"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSubobjectReplicator

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 27 · function

```
TSharedRef<FObjectTestReplicator> UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSubobjectReplicator(const FName BaseName) const
```

AST · строки 27–32

```
29 Объявляет — UTestReflectionObject* Subobject = NewObject<UTestReflectionObject>(TestObject, BaseName);
30 Записывает в TestObject->InstancedSubobject значение Subobject
31 Возвращает MakeShared<FObjectTestReplicator>(Subobject)
```

<a id="sym-148626"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 34 · function

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSenderArgs(FGuid SenderStreamId,EConcertObjectReplicationMode ReplicationMode,uint8 ReplicationRate) const
```

AST · строки 34–43

```
40 Объявляет — ConcertSyncClient::Replication::FJoinReplicatedSessionArgs SenderJoinArgs;
41 Вызывает SenderJoinArgs.Streams.Add(CreateStream(SenderStreamId, ReplicationMode, ReplicationRate))
42 Возвращает SenderJoinArgs
```

<a id="sym-148627"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 45 · function

```
FConcertReplicationStream UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStream(FGuid SenderStreamId,EConcertObjectReplicationMode ReplicationMode,uint8 ReplicationRate) const
```

AST · строки 45–52

```
47 Объявляет — FConcertReplicationStream SendingStream;
48 Записывает в SendingStream.BaseDescription.Identifier значение SenderStreamId
49 Записывает в SendingStream.BaseDescription.FrequencySettings.Defaults значение { ReplicationMode, ReplicationRate }
50 Вызывает AddToStream(SendingStream)
51 Возвращает SendingStream
```

<a id="sym-148628"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStreamWithProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 54 · function

```
FConcertReplicationStream UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStreamWithProperties(FGuid SenderStreamId,EPropertyTypeFlags PropertyTypeFlags,EConcertObjectReplicationMode ReplicationMode,uint8 ReplicationRate) const
```

AST · строки 54–61

```
56 Объявляет — FConcertReplicationStream SendingStream;
57 Записывает в SendingStream.BaseDescription.Identifier значение SenderStreamId
58 Записывает в SendingStream.BaseDescription.FrequencySettings.Defaults значение { ReplicationMode, ReplicationRate }
59 Вызывает AddToStreamWithProperties(SendingStream, PropertyTypeFlags)
60 Возвращает SendingStream
```

<a id="sym-148629"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 63 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStream(FConcertReplicationStream & Stream,EConcertObjectReplicationMode ReplicationMode,uint8 ReplicationRate) const
```

AST · строки 63–78

```
65 Объявляет — FConcertReplicatedObjectInfo ReplicatedObjectInfo { TestObject->GetClass() };
66 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(*TestObject->GetClass(), [&ReplicatedObjectInfo](FConcertPropertyChain&& Chain) { ReplicatedObjectInfo.PropertySelection.ReplicatedProperties.Emplace(MoveTemp(Chain)); return EBreakBehavior::Continue; })
71 Вызывает Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Add(TestObject, ReplicatedObjectInfo)
73 Объявляет — const FConcertObjectReplicationSettings FrequencySettings { ReplicationMode, ReplicationRate };
74 Если (Stream.BaseDescription.FrequencySettings.Defaults != FrequencySettings)
76   Вызывает Stream.BaseDescription.FrequencySettings.ObjectOverrides.Add(TestObject, FrequencySettings)
```

<a id="sym-148630"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStream::__anonab9f52ad0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 67 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStream::__anonab9f52ad0102(FConcertPropertyChain&& Chain)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [&ReplicatedObjectInfo]
68 Вызывает ReplicatedObjectInfo.PropertySelection.ReplicatedProperties.Emplace(MoveTemp(Chain))
69 Возвращает EBreakBehavior::Continue
```

<a id="sym-148631"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStreamWithProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 80 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStreamWithProperties(FConcertReplicationStream & Stream,EPropertyTypeFlags PropertyTypeFlags,EConcertObjectReplicationMode ReplicationMode,uint8 ReplicationRate) const
```

AST · строки 80–112

```
82 Объявляет — FConcertReplicatedObjectInfo ReplicatedObjectInfo { TestObject->GetClass() };
83 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(*TestObject->GetClass(), [&ReplicatedObjectInfo, PropertyTypeFlags](FConcertPropertyChain&& Chain) { const bool bIsFloat = Chain == TArray<FName>{ TEXT("Float") }; const bool bIsVector = Chain.GetRootProperty() == TEXT("Vector"); if (!EnumHasAnyFlags(PropertyTypeFlags, EPropertyTypeFlags::Float) && bIsFloat) { return EBreakBehavior::Continue; } if (!EnumHasAnyFlags(PropertyTypeFlags, EPropertyTypeFlags::Vector) && bIsVector) { return EBreakBehavior::Continue; } if (!EnumHasAnyFlags(PropertyTypeFlags, EPropertyTypeFlags::Others) && !bIsFloat && !bIsVector) { return EBreakBehavior::Continue; } ReplicatedObjectInfo.PropertySelection.ReplicatedProperties.Emplace(MoveTemp(Chain)); return EBreakBehavior::Continue; })
105 Вызывает Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Add(TestObject, ReplicatedObjectInfo)
107 Объявляет — const FConcertObjectReplicationSettings FrequencySettings { ReplicationMode, ReplicationRate };
108 Если (Stream.BaseDescription.FrequencySettings.Defaults != FrequencySettings)
110   Вызывает Stream.BaseDescription.FrequencySettings.ObjectOverrides.Add(TestObject, FrequencySettings)
```

<a id="sym-148632"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStreamWithProperties::__anonab9f52ad0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 84 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStreamWithProperties::__anonab9f52ad0202(FConcertPropertyChain&& Chain)
```

Лямбда AST · строки 84–104

```
83 Захват лямбды — [&ReplicatedObjectInfo, PropertyTypeFlags]
85 Объявляет — const bool bIsFloat = Chain == TArray<FName>{ TEXT("Float") };
86 Объявляет — const bool bIsVector = Chain.GetRootProperty() == TEXT("Vector");
87 Если (!EnumHasAnyFlags(PropertyTypeFlags, EPropertyTypeFlags::Float) && bIsFloat)
90   Возвращает EBreakBehavior::Continue
92 Если (!EnumHasAnyFlags(PropertyTypeFlags, EPropertyTypeFlags::Vector) && bIsVector)
95   Возвращает EBreakBehavior::Continue
97 Если (!EnumHasAnyFlags(PropertyTypeFlags, EPropertyTypeFlags::Others) && !bIsFloat && !bIsVector)
99   Возвращает EBreakBehavior::Continue
102 Вызывает ReplicatedObjectInfo.PropertySelection.ReplicatedProperties.Emplace(MoveTemp(Chain))
103 Возвращает EBreakBehavior::Continue
```

<a id="sym-148633"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 114 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver(FAutomationTestBase & Test,FObjectReplicationContext Context,TConstArrayView<FGuid> SenderStreams,TFunctionRef<FReceiveReplicationEventSignature> OnServerReceive,TFunctionRef<FReceiveReplicationEventSignature> OnReceiverClientReceive,EPropertyReplicationFlags PropertyFlags) const
```

AST · строки 114–167

```
123 Объявляет — using namespace Private;
124 Объявляет — const auto TestReplicationData_Server = [this, &Test, &Context, &SenderStreams, &OnServerReceive](const FConcertSessionContext& SessionContext, const FConcertReplication_BatchReplicationEvent& Event) { Test.TestEqual(TestName(TEXT("Server received right number of streams"), Context), Event.Streams.Num(), SenderStreams.Num()); for (int32 i = 0; i < Event.Streams.Num(); ++i) { Test.TestEqual(TestName(TEXT("Server received 1 object"), Context), Event.Streams[i].ReplicatedObjects.Num() , 1); Test.TestTrue(TestName(TEXT("Server received from correct stream"), Context), SenderStreams.Contains(Event.Streams[i].StreamId)); const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject; Test.TestEqual(TestName(TEXT("Server's received object has correct path"), Context), ObjectPath, FSoftObjectPath(TestObject)); } OnServerReceive(SessionContext, Event); };
136 Объявляет — const auto TestReplicationData_Client_Receiver = [this, &Test, &Context, &SenderStreams, &OnReceiverClientReceive](const FConcertSessionContext& SessionContext, const FConcertReplication_BatchReplicationEvent& Event) { Test.TestEqual(TestName(TEXT("Client 2 received right number of streams"), Context), Event.Streams.Num(), SenderStreams.Num()); for (int32 i = 0; i < Event.Streams.Num(); ++i) { Test.TestEqual(TestName(TEXT("Client 2 received 1 object"), Context), Event.Streams[i].ReplicatedObjects.Num() , 1); Test.TestTrue(TestName(TEXT("Client 2 received from correct stream"), Context), SenderStreams.Contains(Event.Streams[i].StreamId)); const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject; Test.TestEqual(TestName(TEXT("Client 2's received object has correct path"), Context), ObjectPath, FSoftObjectPath(TestObject)); } OnReceiverClientReceive(SessionContext, Event); };
148 Объявляет — const FDelegateHandle ServerHandle = Context.Server.GetServerSessionMock()->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Server);
149 Объявляет — const FDelegateHandle ClientHandle = Context.Receiver.GetClientSessionMock()->RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(TestReplicationData_Client_Receiver);
155 Вызывает SetTestValues(PropertyFlags)
156 Вызывает Context.Sender.TickClient()
159 Вызывает Context.Server.TickServer()
162 Вызывает SetDifferentValues(PropertyFlags)
163 Вызывает Context.Receiver.TickClient()
165 Вызывает Context.Server.GetServerSessionMock()->UnregisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(ServerHandle)
166 Вызывает Context.Receiver.GetClientSessionMock()->UnregisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(ClientHandle)
```

<a id="sym-148634"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver::__anonab9f52ad0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 125 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver::__anonab9f52ad0302(const FConcertSessionContext& SessionContext, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 125–135

```
124 Захват лямбды — [this, &Test, &Context, &SenderStreams, &OnServerReceive]
126 Вызывает Test.TestEqual(TestName(TEXT("Server received right number of streams"), Context), Event.Streams.Num(), SenderStreams.Num())
127 Цикл — for (int32 i = 0; i < Event.Streams.Num(); ++i)
129   Вызывает Test.TestEqual(TestName(TEXT("Server received 1 object"), Context), Event.Streams[i].ReplicatedObjects.Num() , 1)
130   Вызывает Test.TestTrue(TestName(TEXT("Server received from correct stream"), Context), SenderStreams.Contains(Event.Streams[i].StreamId))
131   Объявляет — const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject;
132   Вызывает Test.TestEqual(TestName(TEXT("Server's received object has correct path"), Context), ObjectPath, FSoftObjectPath(TestObject))
134 Вызывает OnServerReceive(SessionContext, Event)
```

<a id="sym-148635"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver::__anonab9f52ad0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 137 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver::__anonab9f52ad0402(const FConcertSessionContext& SessionContext, const FConcertReplication_BatchReplicationEvent& Event)
```

Лямбда AST · строки 137–147

```
136 Захват лямбды — [this, &Test, &Context, &SenderStreams, &OnReceiverClientReceive]
138 Вызывает Test.TestEqual(TestName(TEXT("Client 2 received right number of streams"), Context), Event.Streams.Num(), SenderStreams.Num())
139 Цикл — for (int32 i = 0; i < Event.Streams.Num(); ++i)
141   Вызывает Test.TestEqual(TestName(TEXT("Client 2 received 1 object"), Context), Event.Streams[i].ReplicatedObjects.Num() , 1)
142   Вызывает Test.TestTrue(TestName(TEXT("Client 2 received from correct stream"), Context), SenderStreams.Contains(Event.Streams[i].StreamId))
143   Объявляет — const FSoftObjectPath ObjectPath = Event.Streams[i].ReplicatedObjects.IsEmpty() ? FSoftObjectPath{} : Event.Streams[i].ReplicatedObjects[0].ReplicatedObject;
144   Вызывает Test.TestEqual(TestName(TEXT("Client 2's received object has correct path"), Context), ObjectPath, FSoftObjectPath(TestObject))
146 Вызывает OnReceiverClientReceive(SessionContext, Event)
```

<a id="sym-148636"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetTestValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 169 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetTestValues(EPropertyReplicationFlags PropertyFlags) const
```

AST · строки 169–180

```
171 Объявляет — const bool bSendCDOValues = EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::SendCDOValues);
172 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Float))
174   Записывает в TestObject->Float значение bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Float : SentFloat
176 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Vector))
178   Записывает в TestObject->Vector значение bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Vector : SentVector
```

<a id="sym-148637"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetDifferentValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 182 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetDifferentValues(EPropertyReplicationFlags PropertyFlags) const
```

AST · строки 182–192

```
184 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Float))
186   Записывает в TestObject->Float значение DifferentFloat
188 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Vector))
190   Записывает в TestObject->Vector значение DifferentVector
```

<a id="sym-148638"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereReplicated

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 194 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereReplicated(FAutomationTestBase & Test,EPropertyReplicationFlags PropertyFlags,const TCHAR * Context) const
```

AST · строки 194–211

```
196 Объявляет — using namespace Private;
198 Объявляет — const bool bSendCDOValues = EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::SendCDOValues);
199 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Float))
201   Объявляет — const float ExpectedValue = bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Float : SentFloat;
202   Объявляет — const bool bWasReplicated = Test.TestEqual(TestName(TEXT("Float"), Context), TestObject->Float, ExpectedValue);
203   Вызывает Test.AddErrorIfFalse(bWasReplicated, TestName(TEXT("Failed to replicate \"Float\" property"), Context))
205 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Vector))
207   Объявляет — const FVector ExpectedValue = bSendCDOValues ? GetMutableDefault<UTestReflectionObject>()->Vector : SentVector;
208   Объявляет — const bool bWasReplicated = Test.TestEqual(TestName(TEXT("Vector"), Context), TestObject->Vector, ExpectedValue);
209   Вызывает Test.AddErrorIfFalse(bWasReplicated, TestName(TEXT("Failed to replicate \"Vector\" property"), Context))
```

<a id="sym-148639"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereNotReplicated

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.cpp, строка 213 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereNotReplicated(FAutomationTestBase & Test,EPropertyReplicationFlags PropertyFlags,const TCHAR * Context) const
```

AST · строки 213–227

```
215 Объявляет — using namespace Private;
217 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Float))
219   Объявляет — const bool bWasNotReplicated = Test.TestEqual(TestName(TEXT("Float"), Context), TestObject->Float, DifferentFloat);
220   Вызывает Test.AddErrorIfFalse(bWasNotReplicated, TestName(TEXT("Probably \"Float\" property was replicated even though it was not supposed to be!"), Context))
222 Если (EnumHasAnyFlags(PropertyFlags, EPropertyReplicationFlags::Vector))
224   Объявляет — const bool bWasNotReplicated = Test.TestEqual(TestName(TEXT("Vector"), Context), TestObject->Vector, DifferentVector);
225   Вызывает Test.AddErrorIfFalse(bWasNotReplicated, TestName(TEXT("Probably \"Vector\" property was replicated even though it was not supposed to be!"), Context))
```

<a id="sym-148640"></a>

## UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 33 · prototype

```
UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS(EPropertyReplicationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-148641"></a>

## UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 44 · prototype

```
UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS(EPropertyTypeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-148642"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 75 · prototype

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-148643"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 76 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator(UTestReflectionObject * TestObject)
```

AST · строки 76–76

```
76 Инициализирует — : TestObject(TestObject)
76 Пустое тело функции.
```

<a id="sym-148644"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 77 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator(const FName BaseName)
```

AST · строки 77–77

```
77 Инициализирует — : TestObject(NewObject<UTestReflectionObject>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UTestReflectionObject::StaticClass(), BaseName)))
77 Пустое тело функции.
```

<a id="sym-148645"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 78 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::FObjectTestReplicator(UPackage * Package)
```

AST · строки 78–78

```
78 Инициализирует — : TestObject(NewObject<UTestReflectionObject>(Package))
78 Пустое тело функции.
```

<a id="sym-148646"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSubobjectReplicator

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 81 · prototype

```
TSharedRef<FObjectTestReplicator> UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSubobjectReplicator(const FName BaseName=NAME_None) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148625)

Комментарий исходника

```
Create a subobject of TestObject, assigns it to TestObject->InstancedSubobject, and returns a replicator for replicating it.
```

<a id="sym-148647"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSenderArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 84 · prototype

```
ConcertSyncClient::Replication::FJoinReplicatedSessionArgs UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateSenderArgs(FGuid SenderStreamId=FGuid::NewGuid (),EConcertObjectReplicationMode ReplicationMode=EConcertObjectReplicationMode::Realtime,uint8 ReplicationRate=30) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148626)

Комментарий исходника

```
Util for creating join args for replicating TestObject.
```

<a id="sym-148648"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 91 · prototype

```
FConcertReplicationStream UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStream(FGuid SenderStreamId=FGuid::NewGuid (),EConcertObjectReplicationMode ReplicationMode=EConcertObjectReplicationMode::Realtime,uint8 ReplicationRate=30) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148627)

Комментарий исходника

```
Util for creating a stream that replicates TestObject.
```

<a id="sym-148649"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStreamWithProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 97 · prototype

```
FConcertReplicationStream UE::ConcertSyncTests::Replication::FObjectTestReplicator::CreateStreamWithProperties(FGuid SenderStreamId=FGuid::NewGuid (),EPropertyTypeFlags PropertyTypeFlags=EPropertyTypeFlags::All,EConcertObjectReplicationMode ReplicationMode=EConcertObjectReplicationMode::Realtime,uint8 ReplicationRate=30) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148628)

Комментарий исходника

```
Util for creating a stream that replicates TestObject and specifies the properties.
```

<a id="sym-148650"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 105 · prototype

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStream(FConcertReplicationStream & Stream,EConcertObjectReplicationMode ReplicationMode=EConcertObjectReplicationMode::Realtime,uint8 ReplicationRate=30) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148629)

Комментарий исходника

```
Util adding replication settings for TestObject to a stream
```

<a id="sym-148651"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStreamWithProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 111 · prototype

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::AddToStreamWithProperties(FConcertReplicationStream & Stream,EPropertyTypeFlags PropertyTypeFlags=EPropertyTypeFlags::All,EConcertObjectReplicationMode ReplicationMode=EConcertObjectReplicationMode::Realtime,uint8 ReplicationRate=30) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148631)

Комментарий исходника

```
Util adding replication settings for TestObject to a stream and specifies the properties.
```

<a id="sym-148652"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::__anon0771ec920102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 123 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::__anon0771ec920102(auto&, auto&)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Пустое тело функции.
```

<a id="sym-148653"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::__anon0771ec920202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 124 · function

```
UE::ConcertSyncTests::Replication::FObjectTestReplicator::__anon0771ec920202(auto&, auto&)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Пустое тело функции.
```

<a id="sym-148654"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 119 · prototype

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::SimulateSendObjectToReceiver(FAutomationTestBase & Test,FObjectReplicationContext Context,TConstArrayView<FGuid> SenderStreams,TFunctionRef<FReceiveReplicationEventSignature> OnServerReceive=[](auto &,auto &){},TFunctionRef<FReceiveReplicationEventSignature> OnReceiverClientReceive=[](auto &,auto &){},EPropertyReplicationFlags PropertyFlags=EPropertyReplicationFlags::All) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148633)

Комментарий исходника

```
This overload allows you to send properties but from multiple streams.
```

<a id="sym-148655"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetTestValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 129 · prototype

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetTestValues(EPropertyReplicationFlags PropertyFlags=EPropertyReplicationFlags::All) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148636)

Комментарий исходника

```
Sets the specified properties to its test values
```

<a id="sym-148656"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetDifferentValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 131 · prototype

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::SetDifferentValues(EPropertyReplicationFlags PropertyFlags=EPropertyReplicationFlags::All) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148637)

Комментарий исходника

```
Sets the specified properties to values different from the test values
```

<a id="sym-148657"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereReplicated

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 135 · prototype

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereReplicated(FAutomationTestBase & Test,EPropertyReplicationFlags PropertyFlags=EPropertyReplicationFlags::All,const TCHAR * Context=nullptr) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148638)

Комментарий исходника

```
Tests that the specified properties are equal to their test values
```

<a id="sym-148658"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereNotReplicated

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 137 · prototype

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereNotReplicated(FAutomationTestBase & Test,EPropertyReplicationFlags PropertyFlags=EPropertyReplicationFlags::All,const TCHAR * Context=nullptr) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148639)

Комментарий исходника

```
Tests that the specified properties are equal to the values different from the test values (i.e. the values SetDifferentValues sets).
```

<a id="sym-148659"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereReplicated

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 139 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereReplicated(FAutomationTestBase & Test,const TCHAR * Context,EPropertyReplicationFlags PropertyFlags=EPropertyReplicationFlags::All) const
```

Передаёт управление TestValuesWereReplicated с аргументами Test, PropertyFlags, Context. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает TestValuesWereReplicated(Test, PropertyFlags, Context)
```

<a id="sym-148660"></a>

## UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereNotReplicated

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ObjectTestReplicator.h, строка 140 · function

```
void UE::ConcertSyncTests::Replication::FObjectTestReplicator::TestValuesWereNotReplicated(FAutomationTestBase & Test,const TCHAR * Context,EPropertyReplicationFlags PropertyFlags=EPropertyReplicationFlags::All) const
```

Передаёт управление TestValuesWereNotReplicated с аргументами Test, PropertyFlags, Context. Сам вызов записан как отдельная инструкция.

AST · строки 140–140

```
140 Вызывает TestValuesWereNotReplicated(Test, PropertyFlags, Context)
```

<a id="sym-148661"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::TickClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.cpp, строка 13 · function

```
void UE::ConcertSyncTests::Replication::FReplicationClient::TickClient(float FakeDeltaTime)
```

AST · строки 13–16

```
15 Вызывает ClientSessionMock->OnTick().Broadcast(*ClientSessionMock, FakeDeltaTime)
```

<a id="sym-148662"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.cpp, строка 18 · function

```
TFuture<ConcertSyncClient::Replication::FJoinReplicatedSessionResult> UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplication(ConcertSyncClient::Replication::FJoinReplicatedSessionArgs Args,EReplicationClientFlags TestFlags)
```

AST · строки 18–49

```
23 Если (EnumHasAnyFlags(TestFlags, EReplicationClientFlags::UseRealReplicationBridge))
25   Записывает в BridgeUsed значение ConcertSyncClient::TestInterface::CreateClientReplicationBridge()
27 Иначе
29   Записывает в BridgeMock значение MakeShared<FConcertClientReplicationBridgeMock>()
30   Записывает в BridgeUsed значение BridgeMock
32 Записывает в ClientReplicationManager значение ConcertSyncClient::TestInterface::CreateClientReplicationManager(ClientSessionMock, *BridgeUsed, SessionFlags)
35 Объявляет — bool bSuccess = false;
36 Объявляет — TFuture<ConcertSyncClient::Replication::FJoinReplicatedSessionResult> Future = ClientReplicationManager->JoinReplicationSession(Args) .Next([&bSuccess](ConcertSyncClient::Replication::FJoinReplicatedSessionResult&& Result) { bSuccess = Result.ErrorCode == EJoinReplicationErrorCode::Success; return Result; });
43 Если (!EnumHasAnyFlags(TestFlags, EReplicationClientFlags::SkipJoinTest))
45   Вызывает TestContext.TestTrue(TEXT("Replication joined successfully"), bSuccess)
48 Возвращает Future
```

<a id="sym-148663"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplication::__anon8c3cb95a0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.cpp, строка 38 · function

```
UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplication::__anon8c3cb95a0102(ConcertSyncClient::Replication::FJoinReplicatedSessionResult&& Result)
```

Лямбда AST · строки 38–41

```
37 Захват лямбды — [&bSuccess]
39 Записывает в bSuccess значение Result.ErrorCode == EJoinReplicationErrorCode::Success
40 Возвращает Result
```

<a id="sym-148664"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplicationAsListener

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.cpp, строка 51 · function

```
TFuture<ConcertSyncClient::Replication::FJoinReplicatedSessionResult> UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplicationAsListener(TArray<UObject * > ObjectsToReceive)
```

AST · строки 51–69

```
55 Возвращает JoinReplication() .Next([this, ObjectsToReceive = MoveTemp(ObjectsToReceive)](ConcertSyncClient::Replication::FJoinReplicatedSessionResult&& Result) { if (Result.ErrorCode != EJoinReplicationErrorCode::Success) { return Result; } for (UObject* Object : ObjectsToReceive) { BridgeMock->InjectAvailableObject(*Object); } return Result; })
```

<a id="sym-148665"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplicationAsListener::__anon8c3cb95a0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.cpp, строка 57 · function

```
UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplicationAsListener::__anon8c3cb95a0202(ConcertSyncClient::Replication::FJoinReplicatedSessionResult&& Result)
```

Лямбда AST · строки 57–68

```
56 Захват лямбды — [this, ObjectsToReceive = MoveTemp(ObjectsToReceive)]
58 Если (Result.ErrorCode != EJoinReplicationErrorCode::Success)
60   Возвращает Result
63 Перебор — for (UObject* Object : ObjectsToReceive)
65   Вызывает BridgeMock->InjectAvailableObject(*Object)
67 Возвращает Result
```

<a id="sym-148666"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::LeaveReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.cpp, строка 71 · function

```
void UE::ConcertSyncTests::Replication::FReplicationClient::LeaveReplication() const
```

Передаёт управление ClientReplicationManager->LeaveReplicationSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает ClientReplicationManager->LeaveReplicationSession()
```

<a id="sym-148667"></a>

## UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 31 · prototype

```
UE::ConcertSyncTests::Replication::ENUM_CLASS_FLAGS(EReplicationClientFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-148668"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::FReplicationClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 38 · function

```
UE::ConcertSyncTests::Replication::FReplicationClient::FReplicationClient(const FGuid & ClientEndPointId,EConcertSyncSessionFlags SessionFlags,FConcertServerSessionMock & Server,FAutomationTestBase & TestContext,FConcertClientInfo ClientInfo={})
```

AST · строки 38–43

```
39 Инициализирует — : ClientEndPointId(ClientEndPointId) , SessionFlags(SessionFlags) , TestContext(TestContext) , ClientSessionMock(MakeShared<FConcertClientSessionMock>(ClientEndPointId, Server, MoveTemp(ClientInfo)))
43 Пустое тело функции.
```

<a id="sym-148669"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::TickClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 46 · prototype

```
void UE::ConcertSyncTests::Replication::FReplicationClient::TickClient(float FakeDeltaTime=1.f/60.f)
```

[Разбор связанной реализации](symbols-0149.md#sym-148661)

Комментарий исходника

```
Lets the client process any messages that have come in.
```

<a id="sym-148670"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 49 · prototype

```
TFuture<ConcertSyncClient::Replication::FJoinReplicatedSessionResult> UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplication(ConcertSyncClient::Replication::FJoinReplicatedSessionArgs Args={},EReplicationClientFlags TestFlags=EReplicationClientFlags::None)
```

[Разбор связанной реализации](symbols-0149.md#sym-148662)

Комментарий исходника

```
Joins the client into replication allowing them to participate in replication
```

<a id="sym-148671"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplicationAsListener

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 54 · prototype

```
TFuture<ConcertSyncClient::Replication::FJoinReplicatedSessionResult> UE::ConcertSyncTests::Replication::FReplicationClient::JoinReplicationAsListener(TArray<UObject * > ObjectsToReceive)
```

[Разбор связанной реализации](symbols-0149.md#sym-148664)

Комментарий исходника

```
This overload joins replication and injects the objects into the FConcertClientReplicationBridgeMock so they can be received.
```

<a id="sym-148672"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::LeaveReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 59 · prototype

```
void UE::ConcertSyncTests::Replication::FReplicationClient::LeaveReplication() const
```

[Разбор связанной реализации](symbols-0149.md#sym-148666)

Комментарий исходника

```
Leaves the session's replication.
```

<a id="sym-148673"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::GetEndpointId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 61 · function

```
const FGuid & UE::ConcertSyncTests::Replication::FReplicationClient::GetEndpointId() const
```

Границы Ctags · строки 61–61

```
61 Возвращает ClientEndPointId
```

<a id="sym-148674"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::GetClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 62 · function

```
const FConcertClientInfo & UE::ConcertSyncTests::Replication::FReplicationClient::GetClientInfo() const
```

Возвращает результат ClientSessionMock->GetLocalClientInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–62

```
62 Возвращает ClientSessionMock->GetLocalClientInfo()
```

<a id="sym-148675"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::GetClientSessionMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 64 · function

```
TSharedRef<FConcertClientSessionBaseMock> UE::ConcertSyncTests::Replication::FReplicationClient::GetClientSessionMock() const
```

AST · строки 64–64

```
64 Возвращает ClientSessionMock
```

<a id="sym-148676"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::GetBridgeMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 65 · function

```
FConcertClientReplicationBridgeMock & UE::ConcertSyncTests::Replication::FReplicationClient::GetBridgeMock() const
```

Границы Ctags · строки 65–65

```
65 Вызывает checkf(BridgeMock, TEXT("You forgot to call JoinReplication"))
65 Возвращает *BridgeMock
```

<a id="sym-148677"></a>

## UE::ConcertSyncTests::Replication::FReplicationClient::GetClientReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationClient.h, строка 66 · function

```
IConcertClientReplicationManager & UE::ConcertSyncTests::Replication::FReplicationClient::GetClientReplicationManager() const
```

Границы Ctags · строки 66–66

```
66 Вызывает checkf(ClientReplicationManager, TEXT("You forgot to call JoinReplication"))
66 Возвращает *ClientReplicationManager
```

<a id="sym-148678"></a>

## UE::ConcertSyncTests::Replication::FReplicationServer::FReplicationServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationServer.cpp, строка 10 · function

```
UE::ConcertSyncTests::Replication::FReplicationServer::FReplicationServer(FAutomationTestBase & TestContext,EConcertSyncSessionFlags InSessionFlags,TSharedRef<ConcertSyncServer::Replication::IReplicationWorkspace> InWorkspace)
```

AST · строки 10–20

```
15 Инициализирует — : SessionFlags(InSessionFlags) , TestContext(TestContext) , ServerSessionMock(MakeShared<FConcertServerSessionMock>()) , ReplicationWorkspace(MoveTemp(InWorkspace)) , ServerReplicationManager(ConcertSyncServer::TestInterface::CreateServerReplicationManager(ServerSessionMock, *ReplicationWorkspace, InSessionFlags))
20 Пустое тело функции.
```

<a id="sym-148679"></a>

## UE::ConcertSyncTests::Replication::FReplicationServer::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationServer.cpp, строка 22 · function

```
FReplicationClient & UE::ConcertSyncTests::Replication::FReplicationServer::ConnectClient(FConcertClientInfo ClientInfo)
```

Границы Ctags · строки 22–28

```
24 Объявляет — const FGuid ClientEndpointId(0, 0, 0, Clients.Num() + 1);
25 Вызывает Clients.Add(MakeUnique<FReplicationClient>(ClientEndpointId, SessionFlags, *ServerSessionMock, TestContext, MoveTemp(ClientInfo)))
26 Вызывает ServerSessionMock->ConnectClient(ClientEndpointId, *(Clients.Last()->GetClientSessionMock()))
27 Возвращает *Clients.Last()
```

<a id="sym-148680"></a>

## UE::ConcertSyncTests::Replication::FReplicationServer::TickServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationServer.cpp, строка 30 · function

```
void UE::ConcertSyncTests::Replication::FReplicationServer::TickServer(float FakeDeltaTime)
```

AST · строки 30–33

```
32 Вызывает ServerSessionMock->OnTick().Broadcast(*ServerSessionMock, FakeDeltaTime)
```

<a id="sym-148681"></a>

## UE::ConcertSyncTests::Replication::FReplicationServer::FReplicationServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationServer.h, строка 26 · prototype

```
UE::ConcertSyncTests::Replication::FReplicationServer::FReplicationServer(FAutomationTestBase & TestContext,EConcertSyncSessionFlags InSessionFlags=EConcertSyncSessionFlags::Default_MultiUserSession,TSharedRef<ConcertSyncServer::Replication::IReplicationWorkspace> InWorkspace=MakeShared<FReplicationWorkspaceEmptyMock> ())
```

[Разбор связанной реализации](symbols-0149.md#sym-148678)

<a id="sym-148682"></a>

## UE::ConcertSyncTests::Replication::FReplicationServer::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationServer.h, строка 33 · prototype

```
FReplicationClient & UE::ConcertSyncTests::Replication::FReplicationServer::ConnectClient(FConcertClientInfo ClientInfo={})
```

[Разбор связанной реализации](symbols-0149.md#sym-148679)

Комментарий исходника

```
Connects a client to the server.
```

<a id="sym-148683"></a>

## UE::ConcertSyncTests::Replication::FReplicationServer::TickServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationServer.h, строка 36 · prototype

```
void UE::ConcertSyncTests::Replication::FReplicationServer::TickServer(float FakeDeltaTime=1.f/60.f)
```

[Разбор связанной реализации](symbols-0149.md#sym-148680)

Комментарий исходника

```
Lets the server process any messages that have come in.
```

<a id="sym-148684"></a>

## UE::ConcertSyncTests::Replication::FReplicationServer::GetServerSessionMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Replication/Util/Spec/ReplicationServer.h, строка 38 · function

```
const TSharedRef<FConcertServerSessionMock> & UE::ConcertSyncTests::Replication::FReplicationServer::GetServerSessionMock() const
```

Границы Ctags · строки 38–38

```
38 Возвращает ServerSessionMock
```

<a id="sym-148685"></a>

## UE::ConcertSyncTests::FActivityBuilder::FActivityBuilder

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ActivityBuilder.h, строка 18 · function

```
UE::ConcertSyncTests::FActivityBuilder::FActivityBuilder(FScopedSessionDatabaseWithEndpoint & SessionDatabase,uint32 ActivityCount)
```

AST · строки 18–22

```
19 Инициализирует — : SessionDatabase(SessionDatabase)
21 Вызывает Activities.SetNumUninitialized(ActivityCount)
```

<a id="sym-148686"></a>

## UE::ConcertSyncTests::FActivityBuilder::GetActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ActivityBuilder.h, строка 24 · function

```
TArray<FActivityID> UE::ConcertSyncTests::FActivityBuilder::GetActivities() const
```

AST · строки 24–24

```
24 Возвращает Activities
```

<a id="sym-148687"></a>

## UE::ConcertSyncTests::FActivityBuilder::NewMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ActivityBuilder.h, строка 26 · function

```
bool UE::ConcertSyncTests::FActivityBuilder::NewMap(FName MapName,uint32 ActivityIndex,EConcertSyncActivityFlags Flags=EConcertSyncActivityFlags::None)
```

AST · строки 26–38

```
28 Объявляет — FConcertSyncActivity NewPackage;
29 Записывает в NewPackage.Flags значение Flags
30 Записывает в NewPackage.EndpointId значение SessionDatabase.GetEndpoint()
31 Объявляет — FConcertPackageInfo PackageInfo;
32 Объявляет — FConcertPackageDataStream PackageDataStream;
33 Записывает в PackageInfo.PackageName значение MapName
34 Записывает в PackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Added
35 Вызывает SessionDatabase.GetTransactionMaxEventId(PackageInfo.TransactionEventIdAtSave)
36 Объявляет — int64 Dummy;
37 Возвращает SessionDatabase.AddPackageActivity(NewPackage, PackageInfo, PackageDataStream, Activities[ActivityIndex], Dummy)
```

<a id="sym-148688"></a>

## UE::ConcertSyncTests::FActivityBuilder::SaveMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ActivityBuilder.h, строка 40 · function

```
bool UE::ConcertSyncTests::FActivityBuilder::SaveMap(FName MapName,uint32 ActivityIndex,EConcertSyncActivityFlags Flags=EConcertSyncActivityFlags::None)
```

AST · строки 40–52

```
42 Объявляет — FConcertSyncActivity SaveFooPackage;
43 Записывает в SaveFooPackage.Flags значение Flags
44 Записывает в SaveFooPackage.EndpointId значение SessionDatabase.GetEndpoint()
45 Объявляет — FConcertPackageInfo PackageInfo;
46 Объявляет — FConcertPackageDataStream PackageDataStream;
47 Записывает в PackageInfo.PackageName значение MapName
48 Записывает в PackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Saved
49 Вызывает SessionDatabase.GetTransactionMaxEventId(PackageInfo.TransactionEventIdAtSave)
50 Объявляет — int64 Dummy;
51 Возвращает SessionDatabase.AddPackageActivity(SaveFooPackage, PackageInfo, PackageDataStream, Activities[ActivityIndex], Dummy)
```

<a id="sym-148689"></a>

## UE::ConcertSyncTests::FActivityBuilder::DeleteMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ActivityBuilder.h, строка 54 · function

```
bool UE::ConcertSyncTests::FActivityBuilder::DeleteMap(FName MapName,uint32 ActivityIndex,EConcertSyncActivityFlags Flags=EConcertSyncActivityFlags::None)
```

AST · строки 54–66

```
56 Объявляет — FConcertSyncActivity DeleteFooPackage;
57 Записывает в DeleteFooPackage.Flags значение Flags
58 Записывает в DeleteFooPackage.EndpointId значение SessionDatabase.GetEndpoint()
59 Объявляет — FConcertPackageInfo PackageInfo;
60 Объявляет — FConcertPackageDataStream PackageDataStream;
61 Записывает в PackageInfo.PackageName значение MapName
62 Записывает в PackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Deleted
63 Вызывает SessionDatabase.GetTransactionMaxEventId(PackageInfo.TransactionEventIdAtSave)
64 Объявляет — int64 Dummy;
65 Возвращает SessionDatabase.AddPackageActivity(DeleteFooPackage, PackageInfo, PackageDataStream, Activities[ActivityIndex], Dummy)
```

<a id="sym-148690"></a>

## UE::ConcertSyncTests::FActivityBuilder::RenameMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ActivityBuilder.h, строка 68 · function

```
bool UE::ConcertSyncTests::FActivityBuilder::RenameMap(FName OldMapName,FName NewMapName,uint32 SaveActivityIndex,uint32 RenameActivityIndex,EConcertSyncActivityFlags Flags=EConcertSyncActivityFlags::None)
```

AST · строки 68–88

```
70 Объявляет — int64 Dummy;
72 Объявляет — FConcertSyncActivity SaveFoo2Package;
73 Записывает в SaveFoo2Package.Flags значение Flags
74 Записывает в SaveFoo2Package.EndpointId значение SessionDatabase.GetEndpoint()
75 Объявляет — FConcertPackageInfo PackageInfo;
76 Объявляет — FConcertPackageDataStream PackageDataStream;
77 Записывает в PackageInfo.PackageName значение NewMapName
78 Записывает в PackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Saved
79 Вызывает SessionDatabase.GetTransactionMaxEventId(PackageInfo.TransactionEventIdAtSave)
80 Объявляет — bool bSuccess = SessionDatabase.AddPackageActivity(SaveFoo2Package, PackageInfo, PackageDataStream, Activities[SaveActivityIndex], Dummy);
82 Записывает в PackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Renamed
83 Записывает в PackageInfo.PackageName значение OldMapName
84 Записывает в PackageInfo.NewPackageName значение NewMapName
85 Обновляет bSuccess операцией &= с SessionDatabase.AddPackageActivity(SaveFoo2Package, PackageInfo, PackageDataStream, Activities[RenameActivityIndex], Dummy)
87 Возвращает bSuccess
```

<a id="sym-148691"></a>

## UE::ConcertSyncTests::FActivityBuilder::CreateActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ActivityBuilder.h, строка 90 · function

```
bool UE::ConcertSyncTests::FActivityBuilder::CreateActor(FName MapName,uint32 ActivityIndex,FName ActorName=EName::Actor,EConcertSyncActivityFlags Flags=EConcertSyncActivityFlags::None)
```

AST · строки 90–109

```
92 Объявляет — FConcertExportedObject Actor;
93 Записывает в Actor.ObjectId.ObjectName значение ActorName
94 Записывает в Actor.ObjectId.ObjectPackageName значение MapName
95 Записывает в Actor.ObjectId.ObjectOuterPathName значение *FString::Printf(TEXT("%s:PersistentLevel"), *MapName.ToString())
96 Записывает в Actor.ObjectId.ObjectClassPathName значение TEXT("/Script/Engine.StaticMeshActor")
98 Объявляет — FConcertSyncTransactionActivity CreateActorActivity;
99 Записывает в CreateActorActivity.Flags значение Flags
100 Записывает в CreateActorActivity.EndpointId значение SessionDatabase.GetEndpoint()
101 Записывает в CreateActorActivity.EventData.Transaction.TransactionId значение FGuid::NewGuid()
102 Записывает в CreateActorActivity.EventData.Transaction.OperationId значение FGuid::NewGuid()
103 Записывает в Actor.ObjectData.bAllowCreate значение true
104 Записывает в CreateActorActivity.EventData.Transaction.ExportedObjects значение { Actor }
105 Записывает в CreateActorActivity.EventData.Transaction.ModifiedPackages значение { MapName }
106 Вызывает SessionDatabase.GetTransactionMaxEventId(CreateActorActivity.EventId)
107 Объявляет — int64 Dummy;
108 Возвращает SessionDatabase.AddTransactionActivity(CreateActorActivity, Activities[ActivityIndex], Dummy)
```

<a id="sym-148692"></a>

## UE::ConcertSyncTests::GetTestSessionRootPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 16 · function

```
FString UE::ConcertSyncTests::GetTestSessionRootPath()
```

AST · строки 16–19

```
18 Возвращает FPaths::ProjectIntermediateDir() / TEXT("ConcertDataStoreTest")
```

<a id="sym-148693"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::FConcertServerSessionBaseMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 25 · function

```
UE::ConcertSyncTests::FConcertServerSessionBaseMock::FConcertServerSessionBaseMock()
```

AST · строки 25–28

```
26 Инициализирует — : Id(FGuid::NewGuid()) , Name("FConcertServerSessionBaseMock")
28 Пустое тело функции.
```

<a id="sym-148694"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 31 · function

```
const FGuid & UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetId() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Id
```

<a id="sym-148695"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 32 · function

```
const FString & UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetName() const
```

Границы Ctags · строки 32–32

```
32 Возвращает NotMocked<const FString&>(Name)
```

<a id="sym-148696"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::SetName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 33 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::SetName(const FString &)
```

AST · строки 33–33

```
33 Возвращает NotMocked<void>()
```

<a id="sym-148697"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetClientAddress

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 34 · function

```
FMessageAddress UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetClientAddress(const FGuid & ClientEndpointId) const
```

AST · строки 34–34

```
34 Возвращает NotMocked<FMessageAddress>()
```

<a id="sym-148698"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 35 · function

```
const FConcertSessionInfo & UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionInfo() const
```

Границы Ctags · строки 35–35

```
35 Возвращает NotMocked<const FConcertSessionInfo&>(SessionInfo)
```

<a id="sym-148699"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 36 · function

```
FString UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionWorkingDirectory() const
```

AST · строки 36–36

```
36 Возвращает GetTestSessionRootPath() / Id.ToString()
```

<a id="sym-148700"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 37 · function

```
TArray<FGuid> UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionClientEndpointIds() const
```

AST · строки 37–37

```
37 Возвращает NotMocked<TArray<FGuid>>()
```

<a id="sym-148701"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 38 · function

```
TArray<FConcertSessionClientInfo> UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetSessionClients() const
```

AST · строки 38–38

```
38 Возвращает NotMocked<TArray<FConcertSessionClientInfo>>()
```

<a id="sym-148702"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::FindSessionClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 39 · function

```
bool UE::ConcertSyncTests::FConcertServerSessionBaseMock::FindSessionClient(const FGuid &,FConcertSessionClientInfo &) const
```

AST · строки 39–39

```
39 Возвращает NotMocked<bool>()
```

<a id="sym-148703"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 40 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::Startup()
```

AST · строки 40–40

```
40 Возвращает NotMocked<void>()
```

<a id="sym-148704"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 41 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::Shutdown()
```

AST · строки 41–41

```
41 Возвращает NotMocked<void>()
```

<a id="sym-148705"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetScratchpad

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 42 · function

```
FConcertScratchpadRef UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetScratchpad() const
```

AST · строки 42–42

```
42 Возвращает NotMocked<FConcertScratchpadRef>()
```

<a id="sym-148706"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetClientScratchpad

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 43 · function

```
FConcertScratchpadPtr UE::ConcertSyncTests::FConcertServerSessionBaseMock::GetClientScratchpad(const FGuid &) const
```

AST · строки 43–43

```
43 Возвращает NotMocked<FConcertScratchpadRef>()
```

<a id="sym-148707"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 44 · function

```
FDelegateHandle UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalRegisterCustomEventHandler(const FName &,const TSharedRef<IConcertSessionCustomEventHandler> &)
```

AST · строки 44–44

```
44 Возвращает NotMocked<FDelegateHandle>()
```

<a id="sym-148708"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 45 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

AST · строки 45–45

```
45 Возвращает NotMocked<void>()
```

<a id="sym-148709"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 46 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

AST · строки 46–46

```
46 Возвращает NotMocked<void>()
```

<a id="sym-148710"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalClearCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 47 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalClearCustomEventHandler(const FName & EventMessageType)
```

AST · строки 47–47

```
47 Возвращает NotMocked<void>()
```

<a id="sym-148711"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 48 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalSendCustomEvent(const UScriptStruct *,const void *,const TArray<FGuid> &,EConcertMessageFlags,TOptional<FConcertSequencedCustomEvent> InSequenceId={})
```

AST · строки 48–48

```
48 Возвращает NotMocked<void>()
```

<a id="sym-148712"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 49 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalRegisterCustomRequestHandler(const FName &,const TSharedRef<IConcertSessionCustomRequestHandler> &)
```

AST · строки 49–49

```
49 Возвращает NotMocked<void>()
```

<a id="sym-148713"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 50 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalUnregisterCustomRequestHandler(const FName &)
```

AST · строки 50–50

```
50 Возвращает NotMocked<void>()
```

<a id="sym-148714"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 51 · function

```
void UE::ConcertSyncTests::FConcertServerSessionBaseMock::InternalSendCustomRequest(const UScriptStruct *,const void *,const FGuid &,const TSharedRef<IConcertSessionCustomResponseHandler> &)
```

AST · строки 51–51

```
51 Вызывает NotMocked<void>()
```

<a id="sym-148715"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::OnTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 55 · function

```
FOnConcertServerSessionTick & UE::ConcertSyncTests::FConcertServerSessionBaseMock::OnTick()
```

Границы Ctags · строки 55–55

```
55 Возвращает NotMocked<FOnConcertServerSessionTick&>(Tick)
```

<a id="sym-148716"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 56 · function

```
FOnConcertServerSessionClientChanged & UE::ConcertSyncTests::FConcertServerSessionBaseMock::OnSessionClientChanged()
```

Границы Ctags · строки 56–56

```
56 Возвращает NotMocked<FOnConcertServerSessionClientChanged&>(ConnectionChanged)
```

<a id="sym-148717"></a>

## UE::ConcertSyncTests::FConcertServerSessionBaseMock::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 57 · function

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & UE::ConcertSyncTests::FConcertServerSessionBaseMock::OnConcertMessageAcknowledgementReceived()
```

Границы Ctags · строки 57–57

```
57 Возвращает NotMocked<FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint&>(AckReceived)
```

<a id="sym-148718"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::FConcertClientSessionBaseMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 75 · function

```
UE::ConcertSyncTests::FConcertClientSessionBaseMock::FConcertClientSessionBaseMock(FConcertClientInfo ClientInfo)
```

AST · строки 75–79

```
76 Инициализирует — : Id(FGuid::NewGuid()) , Name("FConcertClientSessionBaseMock") , ClientInfo(MoveTemp(ClientInfo))
79 Пустое тело функции.
```

<a id="sym-148719"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 82 · function

```
const FGuid & UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetId() const
```

Границы Ctags · строки 82–82

```
82 Возвращает Id
```

<a id="sym-148720"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetName

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 83 · function

```
const FString & UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetName() const
```

Границы Ctags · строки 83–83

```
83 Возвращает NotMocked<const FString&>(Name)
```

<a id="sym-148721"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 84 · function

```
const FConcertSessionInfo & UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionInfo() const
```

Границы Ctags · строки 84–84

```
84 Возвращает NotMocked<const FConcertSessionInfo&>(SessionInfo)
```

<a id="sym-148722"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 85 · function

```
FString UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionWorkingDirectory() const
```

AST · строки 85–85

```
85 Возвращает GetTestSessionRootPath() / Id.ToString()
```

<a id="sym-148723"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 86 · function

```
TArray<FGuid> UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionClientEndpointIds() const
```

AST · строки 86–86

```
86 Возвращает NotMocked<TArray<FGuid>>()
```

<a id="sym-148724"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 87 · function

```
TArray<FConcertSessionClientInfo> UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionClients() const
```

AST · строки 87–87

```
87 Возвращает NotMocked<TArray<FConcertSessionClientInfo>>()
```

<a id="sym-148725"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::FindSessionClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 88 · function

```
bool UE::ConcertSyncTests::FConcertClientSessionBaseMock::FindSessionClient(const FGuid &,FConcertSessionClientInfo &) const
```

AST · строки 88–88

```
88 Возвращает NotMocked<bool>()
```

<a id="sym-148726"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 89 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::Startup()
```

AST · строки 89–89

```
89 Возвращает NotMocked<void>()
```

<a id="sym-148727"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 90 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::Shutdown()
```

AST · строки 90–90

```
90 Возвращает NotMocked<void>()
```

<a id="sym-148728"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetScratchpad

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 91 · function

```
FConcertScratchpadRef UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetScratchpad() const
```

AST · строки 91–91

```
91 Возвращает NotMocked<FConcertScratchpadRef>()
```

<a id="sym-148729"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetClientScratchpad

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 92 · function

```
FConcertScratchpadPtr UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetClientScratchpad(const FGuid &) const
```

AST · строки 92–92

```
92 Возвращает NotMocked<FConcertScratchpadRef>()
```

<a id="sym-148730"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 93 · function

```
FDelegateHandle UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalRegisterCustomEventHandler(const FName &,const TSharedRef<IConcertSessionCustomEventHandler> &)
```

AST · строки 93–93

```
93 Возвращает NotMocked<FDelegateHandle>()
```

<a id="sym-148731"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 94 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

AST · строки 94–94

```
94 Возвращает NotMocked<void>()
```

<a id="sym-148732"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 95 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

AST · строки 95–95

```
95 Возвращает NotMocked<void>()
```

<a id="sym-148733"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalClearCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 96 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalClearCustomEventHandler(const FName & EventMessageType)
```

AST · строки 96–96

```
96 Возвращает NotMocked<void>()
```

<a id="sym-148734"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 97 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalSendCustomEvent(const UScriptStruct *,const void *,const TArray<FGuid> &,EConcertMessageFlags,TOptional<FConcertSequencedCustomEvent> InSequenceId={})
```

AST · строки 97–97

```
97 Возвращает NotMocked<void>()
```

<a id="sym-148735"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 98 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalRegisterCustomRequestHandler(const FName &,const TSharedRef<IConcertSessionCustomRequestHandler> &)
```

AST · строки 98–98

```
98 Возвращает NotMocked<void>()
```

<a id="sym-148736"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 99 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalUnregisterCustomRequestHandler(const FName &)
```

AST · строки 99–99

```
99 Возвращает NotMocked<void>()
```

<a id="sym-148737"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 100 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::InternalSendCustomRequest(const UScriptStruct *,const void *,const FGuid &,const TSharedRef<IConcertSessionCustomResponseHandler> &)
```

AST · строки 100–100

```
100 Вызывает NotMocked<void>()
```

<a id="sym-148738"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSequencedEventManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 103 · function

```
FConcertSequencedCustomEventManager & UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSequencedEventManager()
```

Границы Ctags · строки 103–106

```
105 Возвращает NotMocked<FConcertSequencedCustomEventManager&>(CustomEventSequenceManager)
```

<a id="sym-148739"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetConnectionStatus

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 108 · function

```
EConcertConnectionStatus UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetConnectionStatus() const
```

AST · строки 108–108

```
108 Возвращает NotMocked<EConcertConnectionStatus>(EConcertConnectionStatus::Connected)
```

<a id="sym-148740"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionClientEndpointId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 109 · function

```
FGuid UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionClientEndpointId() const
```

AST · строки 109–109

```
109 Возвращает NotMocked<FGuid>()
```

<a id="sym-148741"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionServerEndpointId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 110 · function

```
FGuid UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSessionServerEndpointId() const
```

AST · строки 110–110

```
110 Возвращает NotMocked<FGuid>()
```

<a id="sym-148742"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetLocalClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 111 · function

```
const FConcertClientInfo & UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetLocalClientInfo() const
```

Границы Ctags · строки 111–111

```
111 Возвращает ClientInfo
```

<a id="sym-148743"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::UpdateLocalClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 112 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::UpdateLocalClientInfo(const FConcertClientInfoUpdate &)
```

AST · строки 112–112

```
112 Возвращает NotMocked<void>()
```

<a id="sym-148744"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::Connect

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 113 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::Connect()
```

AST · строки 113–113

```
113 Возвращает NotMocked<void>()
```

<a id="sym-148745"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::Disconnect

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 114 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::Disconnect()
```

AST · строки 114–114

```
114 Возвращает NotMocked<void>()
```

<a id="sym-148746"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSendReceiveState

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 116 · function

```
EConcertSendReceiveState UE::ConcertSyncTests::FConcertClientSessionBaseMock::GetSendReceiveState() const
```

AST · строки 116–119

```
118 Возвращает NotMocked<EConcertSendReceiveState>(EConcertSendReceiveState::Default)
```

<a id="sym-148747"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::SetSendReceiveState

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 121 · function

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

AST · строки 121–124

```
123 Возвращает NotMocked<void>()
```

<a id="sym-148748"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 126 · function

```
FOnConcertClientSessionTick & UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnTick()
```

Границы Ctags · строки 126–126

```
126 Возвращает NotMocked<FOnConcertClientSessionTick&>(Tick)
```

<a id="sym-148749"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnConnectionChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 127 · function

```
FOnConcertClientSessionConnectionChanged & UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnConnectionChanged()
```

Границы Ctags · строки 127–127

```
127 Возвращает NotMocked<FOnConcertClientSessionConnectionChanged&>(ConnectionChanged)
```

<a id="sym-148750"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 128 · function

```
FOnConcertClientSessionClientChanged & UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnSessionClientChanged()
```

Границы Ctags · строки 128–128

```
128 Возвращает NotMocked<FOnConcertClientSessionClientChanged&>(ClientChanged)
```

<a id="sym-148751"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnSessionRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 129 · function

```
FOnConcertSessionRenamed & UE::ConcertSyncTests::FConcertClientSessionBaseMock::OnSessionRenamed()
```

Границы Ctags · строки 129–129

```
129 Возвращает NotMocked<FOnConcertSessionRenamed&>(SessionRenamed)
```

<a id="sym-148752"></a>

## UE::ConcertSyncTests::FConcertClientSessionBaseMock::HandleCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 132 · prototype

```
void UE::ConcertSyncTests::FConcertClientSessionBaseMock::HandleCustomEvent(const UScriptStruct * EventType,const void * EventData)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-148753"></a>

## UE::ConcertSyncTests::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 154 · prototype

```
UE::ConcertSyncTests::ENUM_CLASS_FLAGS(EServerSessionTestingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-148754"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::FConcertServerSessionMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 161 · function

```
UE::ConcertSyncTests::FConcertServerSessionMock::FConcertServerSessionMock()
```

AST · строки 161–164

```
163 Вызывает RegisterCustomEventHandler<FConcertSession_LeaveSessionEvent>(this, &FConcertServerSessionMock::HandleClientLeaveEvent)
```

<a id="sym-148755"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::SetTestFlags

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 166 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::SetTestFlags(EServerSessionTestingFlags InFlags)
```

Выполняет присваивание TestFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в TestFlags значение InFlags
```

<a id="sym-148756"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 171 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::InternalSendCustomEvent(const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & TargetEndpointIds,EConcertMessageFlags,TOptional<FConcertSequencedCustomEvent> InSequenceId={})
```

AST · строки 171–186

```
173 Перебор — for (const FGuid& TargetEndPointId : TargetEndpointIds)
175   Объявляет — int i = 0;
176   Перебор — for (const FGuid& ClientEndPointId : ClientEndpoints)
178     Если (TargetEndPointId == ClientEndPointId)
181       Вызывает ClientSessions[i]->HandleCustomEvent(EventType, EventData)
183     Операция — ++i
```

<a id="sym-148757"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 188 · function

```
FDelegateHandle UE::ConcertSyncTests::FConcertServerSessionMock::InternalRegisterCustomEventHandler(const FName & EventMessageType,const TSharedRef<IConcertSessionCustomEventHandler> & Handler)
```

AST · строки 188–192

```
190 Вызывает CustomEventHandlers.FindOrAdd(EventMessageType).Add(Handler)
191 Возвращает Handler->GetHandle()
```

<a id="sym-148758"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 194 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

AST · строки 194–208

```
196 Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(EventMessageType);
197 Если (HandlerArrayPtr)
199   Цикл — for (auto It = HandlerArrayPtr->CreateIterator(); It; ++It)
201     Если ((*It)->GetHandle() == EventHandle)
203       Вызывает It.RemoveCurrent()
204       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-148759"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 210 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

AST · строки 210–224

```
212 Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(EventMessageType);
213 Если (HandlerArrayPtr)
215   Цикл — for (auto It = HandlerArrayPtr->CreateIterator(); It; ++It)
217     Если ((*It)->HasSameObject(EventHandler))
219       Вызывает It.RemoveCurrent()
220       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-148760"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::InternalRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 226 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::InternalRegisterCustomRequestHandler(const FName & RequestMessageType,const TSharedRef<IConcertSessionCustomRequestHandler> & Handler)
```

Передаёт управление CustomRequestHandlers.Add с аргументами RequestMessageType, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает CustomRequestHandlers.Add(RequestMessageType, Handler)
```

<a id="sym-148761"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::InternalUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 231 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::InternalUnregisterCustomRequestHandler(const FName & RequestMessageType)
```

Передаёт управление CustomRequestHandlers.Remove с аргументами RequestMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает CustomRequestHandlers.Remove(RequestMessageType)
```

<a id="sym-148762"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::GetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 236 · function

```
TArray<FGuid> UE::ConcertSyncTests::FConcertServerSessionMock::GetSessionClientEndpointIds() const
```

AST · строки 236–239

```
238 Возвращает ClientEndpoints
```

<a id="sym-148763"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 242 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::ConnectClient(const FGuid & ClientEndpointId,FConcertClientSessionBaseMock & ClientSession)
```

AST · строки 242–250

```
245 Объявляет — FConcertSessionClientInfo Info;
246 Записывает в Info.ClientEndpointId значение ClientEndpointId
247 Вызывает ClientEndpoints.Add(ClientEndpointId)
248 Вызывает ClientSessions.Add(&ClientSession)
249 Вызывает ConnectionChanged.Broadcast(*this, EConcertClientStatus::Connected, Info)
```

<a id="sym-148764"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::DispatchEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 252 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::DispatchEvent(const FGuid & RequesterEndpointId,const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> InSequenceId)
```

AST · строки 252–269

```
255 Если (DestinationEndpointIds.Contains(FGuid{ 0, 0, 0, 0 }))
257   Если (const TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* Handlers = CustomEventHandlers.Find(EventType->GetFName()))
259     Объявляет — FConcertSessionContext DummyContext;
260     Записывает в DummyContext.SourceEndpointId значение RequesterEndpointId
261     Перебор — for (const TSharedPtr<IConcertSessionCustomEventHandler>& Handler : *Handlers)
263       Вызывает Handler->HandleEvent(DummyContext, EventData)
268 Вызывает InternalSendCustomEvent(EventType, EventData, DestinationEndpointIds, Flags, InSequenceId)
```

<a id="sym-148765"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::DispatchRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 272 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::DispatchRequest(const FGuid & RequesterEndpointId,const UScriptStruct * RequestType,const void * RequestData,const TSharedRef<IConcertSessionCustomResponseHandler> & ResponseHandler)
```

AST · строки 272–297

```
274 Если (TSharedPtr<IConcertSessionCustomRequestHandler>* RequestHandler = CustomRequestHandlers.Find(RequestType->GetFName()))
277   Объявляет — FConcertSessionContext Context;
278   Записывает в Context.SourceEndpointId значение RequesterEndpointId
281   Объявляет — FStructOnScope ResponsePayload((*RequestHandler)->GetResponseType());
282   Объявляет — EConcertSessionResponseCode Result = (*RequestHandler)->HandleRequest(Context, RequestData, ResponsePayload.GetStructMemory());
283   Если (Result == EConcertSessionResponseCode::Success || Result == EConcertSessionResponseCode::Failed)
286     Вызывает ResponseHandler->HandleResponse(ResponsePayload.GetStructMemory())
289 Иначе
291   Объявляет — const bool bAllowTimeout = EnumHasAnyFlags(TestFlags, EServerSessionTestingFlags::AllowRequestTimeouts);
292   Если (ensureAlways(bAllowTimeout))
294     Вызывает ResponseHandler->HandleResponse(nullptr)
```

<a id="sym-148766"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::FindSessionClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 299 · function

```
bool UE::ConcertSyncTests::FConcertServerSessionMock::FindSessionClient(const FGuid & EndpointId,FConcertSessionClientInfo & OutSessionClientInfo) const
```

AST · строки 299–313

```
301 Цикл — for (int32 i = 0; i < ClientSessions.Num(); ++i)
303   Если (ClientEndpoints[i] != EndpointId)
305     Переходит к следующей итерации — continue;
308   Объявляет — const FConcertClientSessionBaseMock* ClientSessionMock = ClientSessions[i];
309   Записывает в OutSessionClientInfo значение { EndpointId, ClientSessionMock->GetLocalClientInfo() }
310   Возвращает true
312 Возвращает false
```

<a id="sym-148767"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 315 · function

```
FOnConcertServerSessionClientChanged & UE::ConcertSyncTests::FConcertServerSessionMock::OnSessionClientChanged()
```

Границы Ctags · строки 315–318

```
317 Возвращает ConnectionChanged
```

<a id="sym-148768"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::OnTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 320 · function

```
FOnConcertServerSessionTick & UE::ConcertSyncTests::FConcertServerSessionMock::OnTick()
```

Границы Ctags · строки 320–320

```
320 Возвращает OnTickDelegate
```

<a id="sym-148769"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::HandleClientLeaveEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 340 · function

```
void UE::ConcertSyncTests::FConcertServerSessionMock::HandleClientLeaveEvent(const FConcertSessionContext & Context,const FConcertSession_LeaveSessionEvent & Event)
```

AST · строки 340–349

```
342 Объявляет — const FGuid& ClientEndpointId = Context.SourceEndpointId;
343 Вызывает ClientEndpoints.RemoveSingle(ClientEndpointId)
345 Объявляет — const int32 Index = ClientSessions.IndexOfByPredicate([&ClientEndpointId](FConcertClientSessionBaseMock* SessionMock){ return SessionMock->GetSessionClientEndpointId() == ClientEndpointId; });
346 Вызывает check(ClientSessions.IsValidIndex(Index))
348 Вызывает ConnectionChanged.Broadcast(*this, EConcertClientStatus::Disconnected, { ClientEndpointId })
```

<a id="sym-148770"></a>

## UE::ConcertSyncTests::FConcertServerSessionMock::HandleClientLeaveEvent::__anoneb2fbf0f0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 345 · function

```
UE::ConcertSyncTests::FConcertServerSessionMock::HandleClientLeaveEvent::__anoneb2fbf0f0102(FConcertClientSessionBaseMock* SessionMock)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — [&ClientEndpointId]
345 Возвращает SessionMock->GetSessionClientEndpointId() == ClientEndpointId
```

<a id="sym-148771"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::FConcertClientSessionMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 357 · function

```
UE::ConcertSyncTests::FConcertClientSessionMock::FConcertClientSessionMock(const FGuid & ClientEndpointId,FConcertServerSessionMock & Server,FConcertClientInfo ClientInfo)
```

AST · строки 357–362

```
358 Инициализирует — : FConcertClientSessionBaseMock(MoveTemp(ClientInfo)) , ServerMock(Server) , EndpointId(ClientEndpointId)
361 Пустое тело функции.
```

<a id="sym-148772"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 364 · function

```
FDelegateHandle UE::ConcertSyncTests::FConcertClientSessionMock::InternalRegisterCustomEventHandler(const FName & EventMessageType,const TSharedRef<IConcertSessionCustomEventHandler> & Handler)
```

AST · строки 364–368

```
366 Вызывает CustomEventHandlers.FindOrAdd(EventMessageType).Add(Handler)
367 Возвращает Handler->GetHandle()
```

<a id="sym-148773"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 370 · function

```
void UE::ConcertSyncTests::FConcertClientSessionMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

AST · строки 370–384

```
372 Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(EventMessageType);
373 Если (HandlerArrayPtr)
375   Цикл — for (auto It = HandlerArrayPtr->CreateIterator(); It; ++It)
377     Если ((*It)->GetHandle() == EventHandle)
379       Вызывает It.RemoveCurrent()
380       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-148774"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 386 · function

```
void UE::ConcertSyncTests::FConcertClientSessionMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

AST · строки 386–396

```
388 Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(EventMessageType);
389 Если (HandlerArrayPtr)
391   Вызывает HandlerArrayPtr->RemoveAllSwap([EventHandler](const TSharedPtr<IConcertSessionCustomEventHandler>& InHandler) -> bool { return InHandler->HasSameObject(EventHandler); })
```

<a id="sym-148775"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::InternalUnregisterCustomEventHandler::__anoneb2fbf0f0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 392 · function

```
bool UE::ConcertSyncTests::FConcertClientSessionMock::InternalUnregisterCustomEventHandler::__anoneb2fbf0f0202(const TSharedPtr<IConcertSessionCustomEventHandler>& InHandler)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [EventHandler]
393 Возвращает InHandler->HasSameObject(EventHandler)
```

<a id="sym-148776"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::InternalClearCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 398 · function

```
void UE::ConcertSyncTests::FConcertClientSessionMock::InternalClearCustomEventHandler(const FName & EventMessageType)
```

Передаёт управление CustomEventHandlers.Remove с аргументами EventMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает CustomEventHandlers.Remove(EventMessageType)
```

<a id="sym-148777"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 403 · function

```
void UE::ConcertSyncTests::FConcertClientSessionMock::InternalSendCustomEvent(const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> InSequenceId)
```

Передаёт управление ServerMock.DispatchEvent с аргументами EndpointId, EventType, EventData, DestinationEndpointIds, Flags, InSequenceId. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает ServerMock.DispatchEvent(EndpointId, EventType, EventData, DestinationEndpointIds, Flags, InSequenceId)
```

<a id="sym-148778"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 408 · function

```
void UE::ConcertSyncTests::FConcertClientSessionMock::InternalSendCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & DestinationEndpointId,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

Передаёт управление ServerMock.DispatchRequest с аргументами EndpointId, RequestType, RequestData, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 408–412

```
411 Вызывает ServerMock.DispatchRequest(EndpointId, RequestType, RequestData, Handler)
```

<a id="sym-148779"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::HandleCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 414 · function

```
void UE::ConcertSyncTests::FConcertClientSessionMock::HandleCustomEvent(const UScriptStruct * EventType,const void * EventData)
```

AST · строки 414–425

```
416 Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(EventType->GetFName());
417 Если (HandlerArrayPtr)
419   Объявляет — FConcertSessionContext DummyContext;
420   Перебор — for (const TSharedPtr<IConcertSessionCustomEventHandler>& Handler : *HandlerArrayPtr)
422     Вызывает Handler->HandleEvent(DummyContext, EventData)
```

<a id="sym-148780"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::GetSessionClientEndpointId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 427 · function

```
FGuid UE::ConcertSyncTests::FConcertClientSessionMock::GetSessionClientEndpointId() const
```

AST · строки 427–430

```
429 Возвращает EndpointId
```

<a id="sym-148781"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::GetSessionServerEndpointId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 432 · function

```
FGuid UE::ConcertSyncTests::FConcertClientSessionMock::GetSessionServerEndpointId() const
```

Возвращает результат FGuid с аргументами 0, 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает FGuid(0, 0, 0, 0)
```

<a id="sym-148782"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::Disconnect

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 437 · function

```
void UE::ConcertSyncTests::FConcertClientSessionMock::Disconnect()
```

AST · строки 437–446

```
439 Если (ensure(bIsConnected))
441   Записывает в bIsConnected значение false
442   Объявляет — FConcertSession_LeaveSessionEvent LeaveSessionEvent;
443   Записывает в LeaveSessionEvent.SessionServerEndpointId значение SessionInfo.ServerEndpointId
444   Вызывает ServerMock.DispatchEvent(EndpointId, FConcertSession_LeaveSessionEvent::StaticStruct(), &LeaveSessionEvent, { SessionInfo.ServerEndpointId }, EConcertMessageFlags::ReliableOrdered, {})
```

<a id="sym-148783"></a>

## UE::ConcertSyncTests::FConcertClientSessionMock::OnTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 448 · function

```
FOnConcertClientSessionTick & UE::ConcertSyncTests::FConcertClientSessionMock::OnTick()
```

Границы Ctags · строки 448–448

```
448 Возвращает OnTickDelegate
```

<a id="sym-148784"></a>

## UE::ConcertSyncTests::FConcertClientServerCommunicationTest::FClientInfo::FClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 464 · function

```
UE::ConcertSyncTests::FConcertClientServerCommunicationTest::FClientInfo::FClientInfo(const FGuid & ClientEndPointId,FConcertServerSessionMock & Server,FConcertClientInfo ClientInfo)
```

AST · строки 464–466

```
465 Инициализирует — : ClientSessionMock(MakeShared<FConcertClientSessionMock>(ClientEndPointId, Server, MoveTemp(ClientInfo)))
466 Пустое тело функции.
```

<a id="sym-148785"></a>

## UE::ConcertSyncTests::FConcertClientServerCommunicationTest::FConcertClientServerCommunicationTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 471 · function

```
UE::ConcertSyncTests::FConcertClientServerCommunicationTest::FConcertClientServerCommunicationTest(const FString & InName,const bool bInComplexTask)
```

AST · строки 471–476

```
472 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
474 Объявляет — FAutomationTestFramework& Framework = FAutomationTestFramework::Get();
475 Вызывает Framework.OnTestEndEvent.AddRaw(this, &FConcertClientServerCommunicationTest::CleanUpTest)
```

<a id="sym-148786"></a>

## UE::ConcertSyncTests::FConcertClientServerCommunicationTest::~FConcertClientServerCommunicationTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 478 · function

```
UE::ConcertSyncTests::FConcertClientServerCommunicationTest::~FConcertClientServerCommunicationTest()
```

AST · строки 478–482

```
480 Объявляет — FAutomationTestFramework& Framework = FAutomationTestFramework::Get();
481 Вызывает Framework.OnTestEndEvent.RemoveAll(this)
```

<a id="sym-148787"></a>

## UE::ConcertSyncTests::FConcertClientServerCommunicationTest::ConnectClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 484 · function

```
FClientInfo & UE::ConcertSyncTests::FConcertClientServerCommunicationTest::ConnectClient(FConcertClientInfo ClientInfo={})
```

Границы Ctags · строки 484–490

```
486 Объявляет — const FGuid ClientEndpointId(0, 0, 0, Clients.Num() + 1);
487 Вызывает Clients.Add(MakeUnique<FClientInfo>(ClientEndpointId, *ServerSessionMock, MoveTemp(ClientInfo)))
488 Вызывает ServerSessionMock->ConnectClient(ClientEndpointId, *(Clients.Last()->ClientSessionMock))
489 Возвращает *Clients.Last()
```

<a id="sym-148788"></a>

## UE::ConcertSyncTests::FConcertClientServerCommunicationTest::InitServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 492 · function

```
void UE::ConcertSyncTests::FConcertClientServerCommunicationTest::InitServer()
```

AST · строки 492–498

```
496 Вызывает Clients.Empty()
497 Записывает в ServerSessionMock значение MakeShared<FConcertServerSessionMock>()
```

<a id="sym-148789"></a>

## UE::ConcertSyncTests::FConcertClientServerCommunicationTest::GetServerSessionMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 500 · function

```
const TSharedPtr<FConcertServerSessionMock> & UE::ConcertSyncTests::FConcertClientServerCommunicationTest::GetServerSessionMock() const
```

Границы Ctags · строки 500–500

```
500 Возвращает ServerSessionMock
```

<a id="sym-148790"></a>

## UE::ConcertSyncTests::FConcertClientServerCommunicationTest::CleanUpTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ClientServerCommunicationTest.h, строка 502 · function

```
void UE::ConcertSyncTests::FConcertClientServerCommunicationTest::CleanUpTest(FAutomationTestBase * AutomationTestBase)
```

AST · строки 502–509

```
504 Если (AutomationTestBase == this)
506   Вызывает Clients.Reset()
507   Вызывает ServerSessionMock.Reset()
```

<a id="sym-148791"></a>

## UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalFetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientDataStoreBaseMock.h, строка 16 · function

```
TFuture<FConcertDataStoreResult> UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalFetchOrAdd(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Payload)
```

AST · строки 16–16

```
16 Возвращает NotMocked<TFuture<FConcertDataStoreResult>>()
```

<a id="sym-148792"></a>

## UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalFetchAs

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientDataStoreBaseMock.h, строка 17 · function

```
TFuture<FConcertDataStoreResult> UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalFetchAs(const FName & Key,const UScriptStruct * Type,const FName & TypeName) const
```

AST · строки 17–17

```
17 Возвращает NotMocked<TFuture<FConcertDataStoreResult>>()
```

<a id="sym-148793"></a>

## UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalCompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientDataStoreBaseMock.h, строка 18 · function

```
TFuture<FConcertDataStoreResult> UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalCompareExchange(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Expected,const void * Desired)
```

AST · строки 18–18

```
18 Возвращает NotMocked<TFuture<FConcertDataStoreResult>>()
```

<a id="sym-148794"></a>

## UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalRegisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientDataStoreBaseMock.h, строка 19 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalRegisterChangeNotificationHandler(const FName & Key,const FName & TypeName,const FChangeNotificationHandler & Handler,EConcertDataStoreChangeNotificationOptions Options)
```

AST · строки 19–19

```
19 Вызывает NotMocked<void>()
```

<a id="sym-148795"></a>

## UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalUnregisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientDataStoreBaseMock.h, строка 20 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientDataStoreBaseMock::InternalUnregisterChangeNotificationHandler(const FName & Key)
```

AST · строки 20–20

```
20 Вызывает NotMocked<void>()
```

<a id="sym-148796"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 18 · function

```
IConcertClientSession & UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetSession() const
```

Границы Ctags · строки 18–18

```
18 Возвращает NotMocked<IConcertClientSession&>(*SessionMock)
```

<a id="sym-148797"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 19 · function

```
FGuid UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetWorkspaceLockId() const
```

AST · строки 19–19

```
19 Возвращает NotMocked<FGuid>()
```

<a id="sym-148798"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetResourceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 20 · function

```
FGuid UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetResourceLockId(const FName InResourceName) const
```

AST · строки 20–20

```
20 Возвращает NotMocked<FGuid>()
```

<a id="sym-148799"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::AreResourcesLockedBy

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 21 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::AreResourcesLockedBy(TArrayView<const FName> ResourceNames,const FGuid & ClientId)
```

AST · строки 21–21

```
21 Возвращает NotMocked<bool>()
```

<a id="sym-148800"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::LockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 22 · function

```
TFuture<FConcertResourceLockResponse> UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::LockResources(TArray<FName> InResourceName)
```

AST · строки 22–22

```
22 Возвращает NotMocked<TFuture<FConcertResourceLockResponse>>()
```

<a id="sym-148801"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::UnlockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 23 · function

```
TFuture<FConcertResourceLockResponse> UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::UnlockResources(TArray<FName> InResourceName)
```

AST · строки 23–23

```
23 Возвращает NotMocked<TFuture<FConcertResourceLockResponse>>()
```

<a id="sym-148802"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 24 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::HasSessionChanges() const
```

AST · строки 24–24

```
24 Возвращает NotMocked<bool>()
```

<a id="sym-148803"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GatherSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 25 · function

```
TArray<FName> UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GatherSessionChanges(bool IgnorePersisted)
```

AST · строки 25–25

```
25 Возвращает NotMocked<TArray<FName>>()
```

<a id="sym-148804"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetValidPackageSessionPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 26 · function

```
TOptional<FString> UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetValidPackageSessionPath(FName PackageName) const
```

AST · строки 26–26

```
26 Возвращает NotMocked<TOptional<FString>>()
```

<a id="sym-148805"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::PersistSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 27 · function

```
FPersistResult UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::PersistSessionChanges(FPersistParameters InParam)
```

AST · строки 27–27

```
27 Возвращает NotMocked<FPersistResult>()
```

<a id="sym-148806"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 28 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetActivities(const int64 FirstActivityIdToFetch,const int64 MaxNumActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,TArray<FConcertSessionActivity> & OutActivities) const
```

AST · строки 28–28

```
28 Вызывает NotMocked<void>()
```

<a id="sym-148807"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetLastActivityId

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 29 · function

```
int64 UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetLastActivityId() const
```

AST · строки 29–29

```
29 Возвращает NotMocked<int64>()
```

<a id="sym-148808"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::OnActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 30 · function

```
FOnActivityAddedOrUpdated & UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::OnActivityAddedOrUpdated()
```

Границы Ctags · строки 30–30

```
30 Возвращает NotMocked<FOnActivityAddedOrUpdated&>(OnActivityAddedOrUpdatedDelegate)
```

<a id="sym-148809"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::HasLiveTransactionSupport

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 31 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::HasLiveTransactionSupport(UPackage * InPackage) const
```

AST · строки 31–31

```
31 Возвращает NotMocked<bool>()
```

<a id="sym-148810"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::ShouldIgnorePackageDirtyEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 32 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::ShouldIgnorePackageDirtyEvent(UPackage * InPackage) const
```

AST · строки 32–32

```
32 Возвращает NotMocked<bool>()
```

<a id="sym-148811"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 33 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindTransactionEvent(const int64 TransactionEventId,FConcertSyncTransactionEvent & OutTransactionEvent,const bool bMetaDataOnly) const
```

AST · строки 33–33

```
33 Возвращает NotMocked<bool>()
```

<a id="sym-148812"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindOrRequestTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 34 · function

```
TFuture<TOptional<FConcertSyncTransactionEvent>> UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindOrRequestTransactionEvent(const int64 TransactionEventId,const bool bMetaDataOnly)
```

AST · строки 34–34

```
34 Возвращает NotMocked<TFuture<TOptional<FConcertSyncTransactionEvent>>>()
```

<a id="sym-148813"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 35 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindPackageEvent(const int64 PackageEventId,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

AST · строки 35–35

```
35 Возвращает NotMocked<bool>()
```

<a id="sym-148814"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 36 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FindReplicationEvent(const int64 ReplicationEventId,FConcertSyncReplicationEvent & OutReplicationEvent) const
```

AST · строки 36–36

```
36 Возвращает NotMocked<bool>()
```

<a id="sym-148815"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::OnWorkspaceSynchronized

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 37 · function

```
FOnWorkspaceSynchronized & UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::OnWorkspaceSynchronized()
```

Границы Ctags · строки 37–37

```
37 Возвращает NotMocked<FOnWorkspaceSynchronized&>(OnWorkspaceSynchronizedDelegate)
```

<a id="sym-148816"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::OnFinalizeWorkspaceSyncCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 38 · function

```
FOnFinalizeWorkspaceSyncCompleted & UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::OnFinalizeWorkspaceSyncCompleted()
```

Границы Ctags · строки 38–38

```
38 Возвращает NotMocked<FOnFinalizeWorkspaceSyncCompleted&>(OnFinalizeWorkspaceSyncCompletedDelegate)
```

<a id="sym-148817"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::AddWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 39 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::AddWorkspaceFinalizeDelegate(FName InDelegateName,FCanFinalizeWorkspaceDelegate InDelegate)
```

AST · строки 39–39

```
39 Вызывает NotMocked<void>()
```

<a id="sym-148818"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::RemoveWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 40 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::RemoveWorkspaceFinalizeDelegate(FName InDelegateName)
```

AST · строки 40–40

```
40 Вызывает NotMocked<void>()
```

<a id="sym-148819"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::AddWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 41 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::AddWorkspaceCanProcessPackagesDelegate(FName InDelegateName,FCanProcessPendingPackages Delegate)
```

AST · строки 41–41

```
41 Вызывает NotMocked<void>()
```

<a id="sym-148820"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::RemoveWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 42 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::RemoveWorkspaceCanProcessPackagesDelegate(FName InDelegateName)
```

AST · строки 42–42

```
42 Вызывает NotMocked<void>()
```

<a id="sym-148821"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::IsReloadingPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 43 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::IsReloadingPackage(FName PackageName) const
```

AST · строки 43–43

```
43 Возвращает NotMocked<bool>()
```

<a id="sym-148822"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 44 · function

```
IConcertClientDataStore & UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::GetDataStore()
```

Границы Ctags · строки 44–44

```
44 Возвращает NotMocked<IConcertClientDataStore&>(DataStore)
```

<a id="sym-148823"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::IsAssetModifiedByOtherClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 45 · function

```
bool UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::IsAssetModifiedByOtherClients(const FName & AssetName,int32 * OutOtherClientsWithModifNum,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo,int32 OtherClientsWithModifMaxFetchNum) const
```

AST · строки 45–45

```
45 Возвращает NotMocked<bool>()
```

<a id="sym-148824"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::SetIgnoreOnRestoreFlagForEmittedActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 46 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::SetIgnoreOnRestoreFlagForEmittedActivities(bool bIgnore)
```

AST · строки 46–46

```
46 Вызывает NotMocked<void>()
```

<a id="sym-148825"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::~FConcertClientWorkspaceBaseMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 49 · prototype

```
UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::~FConcertClientWorkspaceBaseMock()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-148826"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FSessionMock::FSessionMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 57 · function

```
UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FSessionMock::FSessionMock()
```

AST · строки 57–57

```
57 Инициализирует — : FConcertClientSessionBaseMock(FConcertClientInfo{})
57 Пустое тело функции.
```

<a id="sym-148827"></a>

## UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FSessionMock::HandleCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/ConcertClientWorkspaceBaseMock.h, строка 58 · function

```
void UE::ConcertSyncTests::Replication::FConcertClientWorkspaceBaseMock::FSessionMock::HandleCustomEvent(const UScriptStruct * EventType,const void * EventData)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-148828"></a>

## UE::ConcertSyncTests::NotMocked

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/MockUtils.h, строка 10 · function

```
T UE::ConcertSyncTests::NotMocked(T Ret)
```

AST · строки 10–10

```
10 Вызывает check(false)
10 Возвращает Ret
```

<a id="sym-148829"></a>

## UE::ConcertSyncTests::NotMocked

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/Mock/MockUtils.h, строка 11 · function

```
T UE::ConcertSyncTests::NotMocked()
```

AST · строки 11–11

```
11 Вызывает check(false)
11 Возвращает T()
```

<a id="sym-148830"></a>

## UE::ConcertSyncTests::FScopedSessionDatabase::FScopedSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ScopedSessionDatabase.h, строка 20 · function

```
UE::ConcertSyncTests::FScopedSessionDatabase::FScopedSessionDatabase(FAutomationTestBase & Test)
```

AST · строки 20–24

```
21 Инициализирует — : Test(Test)
23 Вызывает Open(TestSessionPath_Server)
```

<a id="sym-148831"></a>

## UE::ConcertSyncTests::FScopedSessionDatabase::~FScopedSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ScopedSessionDatabase.h, строка 26 · function

```
UE::ConcertSyncTests::FScopedSessionDatabase::~FScopedSessionDatabase()
```

AST · строки 26–33

```
28 Если (IsValid() && !Close())
30   Вызывает Test.AddError(TEXT("Failed to close server database"))
32 Вызывает IFileManager::Get().DeleteDirectory(*TestSessionPath_Server, false, true)
```

<a id="sym-148832"></a>

## UE::ConcertSyncTests::FScopedSessionDatabaseWithEndpoint::FScopedSessionDatabaseWithEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ScopedSessionDatabaseWithEndpoint.h, строка 14 · function

```
UE::ConcertSyncTests::FScopedSessionDatabaseWithEndpoint::FScopedSessionDatabaseWithEndpoint(FAutomationTestBase & Test)
```

AST · строки 14–24

```
15 Инициализирует — : FScopedSessionDatabase(Test) , EndpointID(FGuid::NewGuid())
18 Объявляет — FConcertSyncEndpointData EndpointData;
19 Вызывает EndpointData.ClientInfo.Initialize()
20 Если (!SetEndpoint(EndpointID, EndpointData))
22   Вызывает Test.AddError(FString::Printf(TEXT("Test may be faulty because endpoint could not be set: %s"), *GetLastError()))
```

<a id="sym-148833"></a>

## UE::ConcertSyncTests::FScopedSessionDatabaseWithEndpoint::GetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/Private/Util/ScopedSessionDatabaseWithEndpoint.h, строка 26 · function

```
const FGuid & UE::ConcertSyncTests::FScopedSessionDatabaseWithEndpoint::GetEndpoint() const
```

Границы Ctags · строки 26–26

```
26 Возвращает EndpointID
```

<a id="sym-148834"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/ConcertClientSharedSlateModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ConcertClientSharedSlate)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-148835"></a>

## UE::ConcertClientSharedSlate::CreateObjectHierarchyForComponentHierarchy

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 18 · function

```
TSharedRef<ConcertSharedSlate::IObjectHierarchyModel> UE::ConcertClientSharedSlate::CreateObjectHierarchyForComponentHierarchy()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FEditorObjectHierarchyModel>()
```

<a id="sym-148836"></a>

## UE::ConcertClientSharedSlate::CreateEditorObjectNameModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 23 · function

```
TSharedRef<ConcertSharedSlate::IObjectNameModel> UE::ConcertClientSharedSlate::CreateEditorObjectNameModel()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FEditorObjectNameModel>()
```

<a id="sym-148837"></a>

## UE::ConcertClientSharedSlate::CreateTransactionalStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 28 · function

```
TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> UE::ConcertClientSharedSlate::CreateTransactionalStreamModel(const TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> & BaseModel,UObject & OwnerObject)
```

AST · строки 28–37

```
33 Возвращает MakeShared<ConcertSharedSlate::FTransactionalReplicationStreamModel>( BaseModel, OwnerObject )
```

<a id="sym-148838"></a>

## UE::ConcertClientSharedSlate::CreateTransactionalStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 39 · function

```
TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> UE::ConcertClientSharedSlate::CreateTransactionalStreamModel()
```

AST · строки 39–54

```
41 Объявляет — constexpr EObjectFlags Flags = RF_Transient | RF_Transactional;
42 Объявляет — UReplicationStreamObject* Object = NewObject<UReplicationStreamObject>(GetTransientPackage(), NAME_None, Flags);
44 Объявляет — TAttribute<FConcertObjectReplicationMap*> Attribute = TAttribute<FConcertObjectReplicationMap*>::CreateLambda([WeakPtr = TWeakObjectPtr<UReplicationStreamObject>(Object)]() -> FConcertObjectReplicationMap* { if (WeakPtr.IsValid()) { return &WeakPtr->ReplicationMap; } return nullptr; });
53 Возвращает CreateTransactionalStreamModel(ConcertSharedSlate::CreateBaseStreamModel(MoveTemp(Attribute)), *Object)
```

<a id="sym-148839"></a>

## UE::ConcertClientSharedSlate::CreateTransactionalStreamModel::__anon4eb2d73c0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 45 · function

```
FConcertObjectReplicationMap * UE::ConcertClientSharedSlate::CreateTransactionalStreamModel::__anon4eb2d73c0102()
```

Лямбда AST · строки 45–51

```
44 Захват лямбды — [WeakPtr = TWeakObjectPtr<UReplicationStreamObject>(Object)]
46 Если (WeakPtr.IsValid())
48   Возвращает &WeakPtr->ReplicationMap
50 Возвращает nullptr
```

<a id="sym-148840"></a>

## UE::ConcertClientSharedSlate::CreateFilterablePropertyTreeView

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 56 · function

```
TSharedRef<ConcertSharedSlate::IPropertyTreeView> UE::ConcertClientSharedSlate::CreateFilterablePropertyTreeView(FFilterablePropertyTreeViewParams Params)
```

AST · строки 56–59

```
58 Возвращает SNew(SFilteredPropertyTreeView, MoveTemp(Params))
```

<a id="sym-148841"></a>

## UE::ConcertClientSharedSlate::CreateDropTargetOutlinerWrapper

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 61 · function

```
ConcertSharedSlate::FWrapOutlinerWidget UE::ConcertClientSharedSlate::CreateDropTargetOutlinerWrapper(FCreateDropTargetOutlinerWrapperParams Params)
```

AST · строки 61–71

```
63 Возвращает ConcertSharedSlate::FWrapOutlinerWidget::CreateLambda([Params = MoveTemp(Params)](const TSharedRef<SWidget>& Widget) { return SNew(SReplicationDropArea) .HandleDroppedObjects(Params.HandleDroppedObjectsDelegate) [ Widget ]; })
```

<a id="sym-148842"></a>

## UE::ConcertClientSharedSlate::CreateDropTargetOutlinerWrapper::__anon4eb2d73c0202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ClientReplicationWidgetFactories.cpp, строка 64 · function

```
UE::ConcertClientSharedSlate::CreateDropTargetOutlinerWrapper::__anon4eb2d73c0202(const TSharedRef<SWidget>& Widget)
```

Лямбда AST · строки 64–70

```
63 Захват лямбды — [Params = MoveTemp(Params)]
65 Возвращает SNew(SReplicationDropArea) .HandleDroppedObjects(Params.HandleDroppedObjectsDelegate) [ Widget ]
```

<a id="sym-148843"></a>

## UE::ConcertClientSharedSlate::FStreamExtenderBySettings::FStreamExtenderBySettings

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Extension/StreamExtenderBySettings.cpp, строка 11 · function

```
UE::ConcertClientSharedSlate::FStreamExtenderBySettings::FStreamExtenderBySettings(TAttribute<const FConcertStreamObjectAutoBindingRules * > InReplicationSettingsAttribute)
```

AST · строки 11–13

```
12 Инициализирует — : ReplicationSettingsAttribute(MoveTemp(InReplicationSettingsAttribute))
13 Пустое тело функции.
```

<a id="sym-148844"></a>

## UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Extension/StreamExtenderBySettings.cpp, строка 15 · function

```
void UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream(UObject & ExtendedObject,ConcertSharedSlate::IStreamExtensionContext & Context)
```

AST · строки 15–30

```
17 Объявляет — const FConcertStreamObjectAutoBindingRules* Settings = ReplicationSettingsAttribute.Get();
18 Если (!ensure(Settings))
20   Завершает вызов без значения
22 Вызывает Settings->AddDefaultPropertiesFromSettings(*ExtendedObject.GetClass(), [&ExtendedObject, &Context](FConcertPropertyChain&& PropertyChain) { Context.AddPropertyTo(ExtendedObject, MoveTemp(PropertyChain)); })
26 Вызывает Settings->DefaultAddedSubobjectRules.MatchSubobjectsRecursively(ExtendedObject, [&ExtendedObject, &Context](UObject& AdditionalObject) { Context.AddAdditionalObject(AdditionalObject); })
```

<a id="sym-148845"></a>

## UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream::__anon8e3fc1d80102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Extension/StreamExtenderBySettings.cpp, строка 23 · function

```
UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream::__anon8e3fc1d80102(FConcertPropertyChain&& PropertyChain)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [&ExtendedObject, &Context]
24 Вызывает Context.AddPropertyTo(ExtendedObject, MoveTemp(PropertyChain))
```

<a id="sym-148846"></a>

## UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream::__anon8e3fc1d80202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Extension/StreamExtenderBySettings.cpp, строка 27 · function

```
UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream::__anon8e3fc1d80202(UObject& AdditionalObject)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [&ExtendedObject, &Context]
28 Вызывает Context.AddAdditionalObject(AdditionalObject)
```

<a id="sym-148847"></a>

## UE::ConcertClientSharedSlate::Private::IsValidComponent

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectHierarchyModel.cpp, строка 16 · function

```
bool UE::ConcertClientSharedSlate::Private::IsValidComponent(const UActorComponent & Component)
```

AST · строки 16–19

```
18 Возвращает !Component.IsVisualizationComponent()
```

<a id="sym-148848"></a>

## UE::ConcertClientSharedSlate::Private::DiscoverComponents

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectHierarchyModel.cpp, строка 21 · function

```
void UE::ConcertClientSharedSlate::Private::DiscoverComponents(const UObject & Object,const TFunctionRef<EBreakBehavior (const TSoftObjectPtr<> & Child,ConcertSharedSlate::EChildRelationship Relationship)> & Callback)
```

AST · строки 21–63

```
26 Объявляет — using namespace ConcertSharedSlate;
28 Если (const AActor* AsActor = Cast<AActor>(&Object))
31   Объявляет — USceneComponent* RootComponent = AsActor->GetRootComponent();
32   Если (IsValid(RootComponent) && IsValidComponent(*RootComponent) && Callback(RootComponent, EChildRelationship::Component) == EBreakBehavior::Break)
34     Завершает вызов без значения
37   Перебор — for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(AsActor))
39     Если (IsValid(Component) && IsValidComponent(*Component) // The only component to be found here should be the root component, the others are found via recursive ForEachDirectChild calls && !Component->IsA<USceneComponent>() && Callback(Component, EChildRelationship::Component) == EBreakBehavior::Break)
45       Выходит из ближайшего цикла или switch — break;
50 Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(&Object))
52   Цикл — for (int32 i = 0; i < SceneComponent->GetNumChildrenComponents(); ++i)
54     Объявляет — USceneComponent* ChildComponent = SceneComponent->GetChildComponent(i);
55     Если (IsValid(ChildComponent) // GetChildComponent can return nullptr sometimes... && IsValidComponent(*ChildComponent) && Callback(ChildComponent, EChildRelationship::Component) == EBreakBehavior::Break)
59       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-148849"></a>

## UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::ForEachDirectChild

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectHierarchyModel.cpp, строка 66 · function

```
void UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::ForEachDirectChild(const TSoftObjectPtr<> & Parent,TFunctionRef<EBreakBehavior (const TSoftObjectPtr<> & Object,ConcertSharedSlate::EChildRelationship Relationship)> Callback,ConcertSharedSlate::EChildRelationshipFlags InclusionFlags) const
```

AST · строки 66–95

```
72 Объявляет — using namespace ConcertSharedSlate;
75 Объявляет — const UObject* Object = Parent.Get();
76 Если (!Object)
78   Завершает вызов без значения
81 Если (EnumHasAnyFlags(InclusionFlags, EChildRelationshipFlags::Component))
83   Вызывает Private::DiscoverComponents(*Object, Callback)
86 Если (EnumHasAnyFlags(InclusionFlags, EChildRelationshipFlags::Subobject))
88   Вызывает ForEachObjectWithOuterBreakable(Object, [&Callback](UObject* Subobject) { // Components were already handled above - do not double report. const bool bContinueIteration = Subobject->IsA<UActorComponent>() || Callback(Subobject, EChildRelationship::Subobject) == EBreakBehavior::Continue; return bContinueIteration; }, EGetObjectsFlags::None)
```

<a id="sym-148850"></a>

## UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::ForEachDirectChild::__anon9c7ba9290102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectHierarchyModel.cpp, строка 89 · function

```
UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::ForEachDirectChild::__anon9c7ba9290102(UObject* Subobject)
```

Лямбда AST · строки 89–93

```
88 Захват лямбды — [&Callback]
91 Объявляет — const bool bContinueIteration = Subobject->IsA<UActorComponent>() || Callback(Subobject, EChildRelationship::Subobject) == EBreakBehavior::Continue;
92 Возвращает bContinueIteration
```

<a id="sym-148851"></a>

## UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::GetParentInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectHierarchyModel.cpp, строка 97 · function

```
TOptional<ConcertSharedSlate::IObjectHierarchyModel::FParentInfo> UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::GetParentInfo(const TSoftObjectPtr<const UObject> & ChildObject) const
```

AST · строки 97–118

```
99 Объявляет — using namespace ConcertSharedSlate;
102 Объявляет — const UObject* Object = ChildObject.Get();
103 Если (!Object)
105   Возвращает {}
108 Если (Object->IsA<AActor>() // Unlikely but theoretically possible that it's an asset or some transient object. || !Object->IsInA(AActor::StaticClass()))
112   Возвращает {}
115 Объявляет — const UObject* Outer = Object->GetOuter();
116 Объявляет — const EChildRelationship Relationship = Object->IsA<UActorComponent>() ? EChildRelationship::Component : EChildRelationship::Subobject;
117 Возвращает FParentInfo{ Outer, Relationship }
```

<a id="sym-148852"></a>

## UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::ForEachDirectChild

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectHierarchyModel.h, строка 25 · prototype

```
void UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::ForEachDirectChild(const TSoftObjectPtr<> & Parent,TFunctionRef<EBreakBehavior (const TSoftObjectPtr<> & Object,ConcertSharedSlate::EChildRelationship Relationship)> Callback,ConcertSharedSlate::EChildRelationshipFlags InclusionFlags) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148849)

Комментарий исходника

```
~ Begin IObjectHierarchy Interface
```

<a id="sym-148853"></a>

## UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::GetParentInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectHierarchyModel.h, строка 30 · prototype

```
TOptional<FParentInfo> UE::ConcertClientSharedSlate::FEditorObjectHierarchyModel::GetParentInfo(const TSoftObjectPtr<const UObject> & ChildObject) const
```

Реализация для этой записи пока не установлена.

<a id="sym-148854"></a>

## UE::ConcertClientSharedSlate::FEditorObjectNameModel::GetObjectDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/Object/EditorObjectNameModel.h, строка 16 · function

```
FText UE::ConcertClientSharedSlate::FEditorObjectNameModel::GetObjectDisplayName(const TSoftObjectPtr<> & ObjectPath) const
```

Возвращает результат ConcertClientSharedSlate::GetObjectDisplayName с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает ConcertClientSharedSlate::GetObjectDisplayName(ObjectPath)
```

<a id="sym-148855"></a>

## UE::ConcertClientSharedSlate::__anone7d3362d0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/ActorSelectionSourceModel.cpp, строка 16 · function

```
UE::ConcertClientSharedSlate::__anone7d3362d0102()
```

Лямбда AST · строки 16–29

```
15 Захват лямбды — [this]
17 Возвращает ConcertSharedSlate::FObjectSourceCategory { ConcertSharedSlate::FBaseDisplayInfo { LOCTEXT("ObjectsCategory.Label", "Add"), LOCTEXT("ObjectsCategory.Tooltip", "Add objects from the open editor world") }, { MakeShared<FSelectedActorsSource>(), MakeShared<FWorldActorSource>() } }
```

<a id="sym-148856"></a>

## UE::ConcertClientSharedSlate::FActorSelectionSourceModel::FActorSelectionSourceModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/ActorSelectionSourceModel.cpp, строка 14 · function

```
UE::ConcertClientSharedSlate::FActorSelectionSourceModel::FActorSelectionSourceModel()
```

AST · строки 14–30

```
15 Инициализирует — : BaseActorCategory([this]() { return ConcertSharedSlate::FObjectSourceCategory { ConcertSharedSlate::FBaseDisplayInfo { LOCTEXT("ObjectsCategory.Label", "Add"), LOCTEXT("ObjectsCategory.Tooltip", "Add objects from the open editor world") }, { MakeShared<FSelectedActorsSource>(), MakeShared<FWorldActorSource>() } }; }())
30 Пустое тело функции.
```

<a id="sym-148857"></a>

## UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetRootSources

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/ActorSelectionSourceModel.cpp, строка 32 · function

```
TArray<ConcertSharedSlate::FObjectSourceCategory> UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetRootSources() const
```

AST · строки 32–36

```
34 Объявляет — ConcertSharedSlate::FObjectSourceCategory ActorCategory = BaseActorCategory;
35 Возвращает { ActorCategory }
```

<a id="sym-148858"></a>

## UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetContextMenuOptions

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/ActorSelectionSourceModel.cpp, строка 38 · function

```
TArray<TSharedRef<ConcertSharedSlate::IObjectSourceModel>> UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetContextMenuOptions(const FSoftObjectPath & Item)
```

AST · строки 38–41

```
40 Возвращает {}
```

<a id="sym-148859"></a>

## UE::ConcertClientSharedSlate::FSelectedActorsSource::GetDisplayInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/SelectedActorsSource.cpp, строка 12 · function

```
ConcertSharedSlate::FSourceDisplayInfo UE::ConcertClientSharedSlate::FSelectedActorsSource::GetDisplayInfo() const
```

AST · строки 12–23

```
14 Возвращает { { LOCTEXT("Label", "Selected Actors"), LOCTEXT("Tooltip", "Add the actors under your current selection in the world outliner"), FSlateIcon{} }, ConcertSharedSlate::ESourceType::AddOnClick }
```

<a id="sym-148860"></a>

## UE::ConcertClientSharedSlate::FSelectedActorsSource::GetNumSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/SelectedActorsSource.cpp, строка 25 · function

```
uint32 UE::ConcertClientSharedSlate::FSelectedActorsSource::GetNumSelectableItems() const
```

AST · строки 25–30

```
27 Возвращает ensure(GEditor) ? GEditor->GetSelectedActors()->Num() : 0
```

<a id="sym-148861"></a>

## UE::ConcertClientSharedSlate::FSelectedActorsSource::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/SelectedActorsSource.cpp, строка 32 · function

```
void UE::ConcertClientSharedSlate::FSelectedActorsSource::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FSelectableObjectInfo & SelectableOption)> Delegate) const
```

AST · строки 32–48

```
34 Если (!ensure(GEditor))
36   Завершает вызов без значения
39 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
40 Цикл — for (int32 i = 0; i < SelectedActors->Num(); ++i)
42   Объявляет — UObject* SelectedActor = SelectedActors->GetSelectedObject(i);
43   Если (SelectedActor && Delegate({ *SelectedActor }) == EBreakBehavior::Break)
45     Завершает вызов без значения
```

<a id="sym-148862"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::GetDisplayInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/WorldActorSource.cpp, строка 17 · function

```
ConcertSharedSlate::FSourceDisplayInfo UE::ConcertClientSharedSlate::FWorldActorSource::GetDisplayInfo() const
```

AST · строки 17–23

```
19 Возвращает {{ LOCTEXT("Label", "Add Actor from World"), LOCTEXT("Tooltip", "Pick an actor from the editor world") }}
```

<a id="sym-148863"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/WorldActorSource.cpp, строка 25 · function

```
uint32 UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems() const
```

AST · строки 25–35

```
27 Возвращает ensure(GWorld) ? Algo::TransformAccumulate(GWorld->GetLevels(), [](ULevel* Level) { return Level ? Algo::CountIf(Level->Actors, [](AActor* Actor){ return Actor && Actor->IsListedInSceneOutliner(); }) : 0; }, 0) : 0
```

<a id="sym-148864"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems::__anon456c7dde0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/WorldActorSource.cpp, строка 29 · function

```
UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems::__anon456c7dde0102(ULevel* Level)
```

Лямбда AST · строки 29–33

```
28 Захват лямбды — []
30 Возвращает Level ? Algo::CountIf(Level->Actors, [](AActor* Actor){ return Actor && Actor->IsListedInSceneOutliner(); }) : 0
```

<a id="sym-148865"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems::__anon456c7dde0102::__anon456c7dde0202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/WorldActorSource.cpp, строка 31 · function

```
UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems::__anon456c7dde0102::__anon456c7dde0202(AActor* Actor)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает Actor && Actor->IsListedInSceneOutliner()
```

<a id="sym-148866"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/ObjectSource/WorldActorSource.cpp, строка 37 · function

```
void UE::ConcertClientSharedSlate::FWorldActorSource::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FSelectableObjectInfo & SelectableOption)> Delegate) const
```

AST · строки 37–52

```
39 Если (!ensure(GWorld))
41   Завершает вызов без значения
44 Цикл — for (TActorIterator<AActor> ActorIt(GWorld); ActorIt; ++ActorIt)
46   Объявляет — AActor* Actor = *ActorIt;
47   Если (Actor && Actor->IsListedInSceneOutliner() && Delegate({ *Actor }) == EBreakBehavior::Break)
49     Завершает вызов без значения
```

<a id="sym-148867"></a>

## UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::SetClass

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.cpp, строка 13 · function

```
void UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::SetClass(UClass * InClass)
```

AST · строки 13–27

```
15 Записывает в Class значение InClass
16 Записывает в NumProperties значение 0
17 Если (!Class.IsValid())
19   Завершает вызов без значения
22 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableProperty(*Class.Get(), [this](const auto&, const auto&) { ++NumProperties; return EBreakBehavior::Continue; })
```

<a id="sym-148868"></a>

## UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::SetClass::__anon27c019210102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.cpp, строка 23 · function

```
UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::SetClass::__anon27c019210102(const auto&, const auto&)
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — [this]
24 Операция — ++NumProperties
25 Возвращает EBreakBehavior::Continue
```

<a id="sym-148869"></a>

## UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::GetDisplayInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.cpp, строка 29 · function

```
ConcertSharedSlate::FSourceDisplayInfo UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::GetDisplayInfo() const
```

AST · строки 29–39

```
31 Возвращает { { LOCTEXT("Label", "Add Property"), FText::GetEmpty(), FSlateIcon() }, ConcertSharedSlate::ESourceType::ShowAsList }
```

<a id="sym-148870"></a>

## UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.cpp, строка 42 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FSelectablePropertyInfo & SelectableOption)> Delegate) const
```

AST · строки 42–53

```
44 Если (!Class.IsValid())
46   Завершает вызов без значения
49 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(*Class.Get(), [this, &Delegate](FConcertPropertyChain&& Property) { return Delegate({ MoveTemp(Property) }); })
```

<a id="sym-148871"></a>

## UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::EnumerateSelectableItems::__anon27c019210202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.cpp, строка 50 · function

```
UE::ConcertClientSharedSlate::FConcertSyncCoreReplicatedPropertySource::EnumerateSelectableItems::__anon27c019210202(FConcertPropertyChain&& Property)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this, &Delegate]
51 Возвращает Delegate({ MoveTemp(Property) })
```

<a id="sym-148872"></a>

## UE::ConcertClientSharedSlate::FSelectPropertyFromUClassModel::ProcessPropertySource

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertySource/SelectPropertyFromUClassModel.cpp, строка 10 · function

```
void UE::ConcertClientSharedSlate::FSelectPropertyFromUClassModel::ProcessPropertySource(const ConcertSharedSlate::FPropertySourceContext & Context,TFunctionRef<void (const ConcertSharedSlate::IPropertySource & Model)> Processor) const
```

AST · строки 10–20

```
15 Объявляет — UClass* LoadedClass = Context.Class.TryLoadClass<UObject>();
16 Вызывает UE_CLOGF(!LoadedClass, LogConcert, Warning, "Could not resolve class %ls. Properties will not be available.", *Context.Class.ToString())
18 Объявляет — FReplicatablePropertySource PropertySource(LoadedClass);
19 Вызывает Processor(PropertySource)
```

<a id="sym-148873"></a>

## UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertyUtils.cpp, строка 10 · function

```
void UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd(const UClass & ObjectClass,TConstArrayView<FConcertPropertyChain> PropertiesToAdd,TFunctionRef<void (FConcertPropertyChain && AdditionalProperty)> Callback)
```

AST · строки 10–29

```
16 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(ObjectClass, [&PropertiesToAdd, &Callback](FConcertPropertyChain&& ConsideredProperty) { const bool bIsChildOfAddedProperty = Algo::AnyOf(PropertiesToAdd, [&ConsideredProperty](const FConcertPropertyChain& AddedProperty) { return ConsideredProperty.IsChildOf(AddedProperty); }); if (bIsChildOfAddedProperty) { Callback(MoveTemp(ConsideredProperty)); } return EBreakBehavior::Continue; })
```

<a id="sym-148874"></a>

## UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd::__anon5dcadb6b0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertyUtils.cpp, строка 17 · function

```
UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd::__anon5dcadb6b0102(FConcertPropertyChain&& ConsideredProperty)
```

Лямбда AST · строки 17–28

```
16 Захват лямбды — [&PropertiesToAdd, &Callback]
18 Объявляет — const bool bIsChildOfAddedProperty = Algo::AnyOf(PropertiesToAdd, [&ConsideredProperty](const FConcertPropertyChain& AddedProperty) { return ConsideredProperty.IsChildOf(AddedProperty); });
22 Если (bIsChildOfAddedProperty)
24   Вызывает Callback(MoveTemp(ConsideredProperty))
27 Возвращает EBreakBehavior::Continue
```

<a id="sym-148875"></a>

## UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd::__anon5dcadb6b0102::__anon5dcadb6b0202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/PropertyUtils.cpp, строка 19 · function

```
UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd::__anon5dcadb6b0102::__anon5dcadb6b0202(const FConcertPropertyChain& AddedProperty)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [&ConsideredProperty]
20 Возвращает ConsideredProperty.IsChildOf(AddedProperty)
```

<a id="sym-148876"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::FTransactionalReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 12 · function

```
UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::FTransactionalReplicationStreamModel(const TSharedRef<IEditableReplicationStreamModel> & WrappedModel,UObject & OwningObject)
```

AST · строки 12–18

```
16 Инициализирует — : FEditableStreamModelProxy(WrappedModel) , OwningObject(&OwningObject)
18 Пустое тело функции.
```

<a id="sym-148877"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 20 · function

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddObjects(TConstArrayView<UObject * > Objects)
```

AST · строки 20–25

```
22 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddObjects", "Add replicated objects"));
23 Вызывает OwningObject->Modify()
24 Вызывает GetWrappedModel()->AddObjects(Objects)
```

<a id="sym-148878"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 27 · function

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

AST · строки 27–32

```
29 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveObjects", "Remove replicated objects"));
30 Вызывает OwningObject->Modify()
31 Вызывает GetWrappedModel()->RemoveObjects(Objects)
```

<a id="sym-148879"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddProperties

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 34 · function

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddProperties(const FSoftObjectPath & SoftObjectPath,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 34–39

```
36 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddProperties", "Add replicated properties"));
37 Вызывает OwningObject->Modify()
38 Вызывает GetWrappedModel()->AddProperties(SoftObjectPath, Properties)
```

<a id="sym-148880"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveProperties

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 41 · function

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveProperties(const FSoftObjectPath & SoftObjectPath,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 41–46

```
43 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveProperties", "Remove replicated properties"));
44 Вызывает OwningObject->Modify()
45 Вызывает GetWrappedModel()->RemoveProperties(SoftObjectPath, Properties)
```

<a id="sym-148881"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::MatchesContext

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 48 · function

```
bool UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 48–69

```
50 Если (!OwningObject.IsValid())
52   Возвращает false
55 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjectContexts)
57   Объявляет — UObject* Object = TransactionObjectPair.Key;
58   Цикл с условием — while (Object != nullptr)
60     Если (Object == OwningObject)
62       Возвращает true
64     Записывает в Object значение Object->GetOuter()
68 Возвращает false
```

<a id="sym-148882"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostUndo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 71 · function

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostUndo(bool bSuccess)
```

AST · строки 71–75

```
73 Вызывает OnObjectsChanged().Broadcast({}, {}, EReplicatedObjectChangeReason::ExternalChange)
74 Вызывает OnPropertiesChanged().Broadcast()
```

<a id="sym-148883"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostRedo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 77 · function

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostRedo(bool bSuccess)
```

AST · строки 77–81

```
79 Вызывает OnObjectsChanged().Broadcast({}, {}, EReplicatedObjectChangeReason::ExternalChange)
80 Вызывает OnPropertiesChanged().Broadcast()
```

<a id="sym-148884"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddReferencedObjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.cpp, строка 83 · function

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами OwningObject. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Collector.AddReferencedObject(OwningObject)
```

<a id="sym-148885"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::FTransactionalReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 24 · prototype

```
UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::FTransactionalReplicationStreamModel(const TSharedRef<IEditableReplicationStreamModel> & WrappedModel,UObject & OwningObject)
```

[Разбор связанной реализации](symbols-0149.md#sym-148876)

<a id="sym-148886"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 30 · prototype

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddObjects(TConstArrayView<UObject * > Objects)
```

[Разбор связанной реализации](symbols-0149.md#sym-148877)

Комментарий исходника

```
~ Begin IEditableReplicationStreamModel Interface
```

<a id="sym-148887"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 31 · prototype

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

[Разбор связанной реализации](symbols-0149.md#sym-148878)

<a id="sym-148888"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddProperties

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 32 · prototype

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddProperties(const FSoftObjectPath &,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0149.md#sym-148879)

<a id="sym-148889"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveProperties

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 33 · prototype

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::RemoveProperties(const FSoftObjectPath &,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0149.md#sym-148880)

<a id="sym-148890"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::MatchesContext

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 37 · prototype

```
bool UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148881)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-148891"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostUndo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 38 · prototype

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0149.md#sym-148882)

<a id="sym-148892"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostRedo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 39 · prototype

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0149.md#sym-148883)

<a id="sym-148893"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddReferencedObjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 43 · prototype

```
void UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0149.md#sym-148884)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-148894"></a>

## UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::GetReferencerName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/Model/TransactionalReplicationStreamModel.h, строка 44 · function

```
FString UE::ConcertSharedSlate::FTransactionalReplicationStreamModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTransactionalReplicationStreamModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает TEXT("FTransactionalReplicationStreamModel")
```

<a id="sym-148895"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::FHideObjectsNotInWorldLogic

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.cpp, строка 12 · function

```
UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::FHideObjectsNotInWorldLogic()
```

AST · строки 12–19

```
14 Если (ensure(GEngine))
16   Вызывает GEngine->OnWorldAdded().AddRaw(this, &FHideObjectsNotInWorldLogic::OnWorldAdded)
17   Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FHideObjectsNotInWorldLogic::OnWorldDestroyed)
```

<a id="sym-148896"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::~FHideObjectsNotInWorldLogic

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.cpp, строка 21 · function

```
UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::~FHideObjectsNotInWorldLogic()
```

AST · строки 21–28

```
23 Если (GEngine)
25   Вызывает GEngine->OnWorldAdded().RemoveAll(this)
26   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
```

<a id="sym-148897"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::ShouldShowObject

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.cpp, строка 30 · function

```
bool UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::ShouldShowObject(const FSoftObjectPath & ObjectPath) const
```

AST · строки 30–54

```
32 Если (!GWorld)
34   Возвращает false
37 Объявляет — const UObject* Object = ObjectPath.ResolveObject();
38 Если (!Object)
41   Возвращает false
44 Если (Object->IsIn(GWorld))
46   Возвращает true
49 Объявляет — const bool bIsInSublevel = GWorld->GetLevels().ContainsByPredicate([&Object](ULevel* Level) { return Level && Object->IsIn(Level); });
53 Возвращает bIsInSublevel
```

<a id="sym-148898"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::ShouldShowObject::__anon04d7d9d40102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.cpp, строка 50 · function

```
UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::ShouldShowObject::__anon04d7d9d40102(ULevel* Level)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&Object]
51 Возвращает Level && Object->IsIn(Level)
```

<a id="sym-148899"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::FModifyObjectInLevelHandler

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.cpp, строка 13 · function

```
UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::FModifyObjectInLevelHandler(ConcertSharedSlate::IEditableReplicationStreamModel & UpdatedModel)
```

AST · строки 13–25

```
16 Инициализирует — : UpdatedModel(UpdatedModel)
18 Если (ensureMsgf(GEngine, TEXT("Expected to be valid at this stage")))
20   Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FModifyObjectInLevelHandler::OnActorDeleted)
24 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FModifyObjectInLevelHandler::OnObjectTransacted)
```

<a id="sym-148900"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::~FModifyObjectInLevelHandler

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.cpp, строка 27 · function

```
UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::~FModifyObjectInLevelHandler()
```

AST · строки 27–34

```
29 Если (GEngine)
31   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
33 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
```

<a id="sym-148901"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnActorDeleted

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.cpp, строка 36 · function

```
void UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnActorDeleted(AActor * Actor) const
```

AST · строки 36–49

```
38 Объявляет — const FSoftObjectPath ActorPath { Actor };
39 Объявляет — TArray<FSoftObjectPath> RemovedObjects { ActorPath };
40 Вызывает UpdatedModel.ForEachSubobject(ActorPath, [&RemovedObjects](const FSoftObjectPath& Subobject) { RemovedObjects.Add(Subobject); return EBreakBehavior::Continue; })
45 Если (!RemovedObjects.IsEmpty())
47   Вызывает UpdatedModel.RemoveObjects(RemovedObjects)
```

<a id="sym-148902"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnActorDeleted::__anon48979e5e0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.cpp, строка 41 · function

```
UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnActorDeleted::__anon48979e5e0102(const FSoftObjectPath& Subobject)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&RemovedObjects]
42 Вызывает RemovedObjects.Add(Subobject)
42 Возвращает EBreakBehavior::Continue
```

<a id="sym-148903"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnObjectTransacted

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.cpp, строка 51 · function

```
void UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent) const
```

AST · строки 51–65

```
53 Объявляет — const bool bIsContainedInModel = UpdatedModel.ContainsObjects({ Object });
54 Объявляет — bool bContainsAnyChildInModel = false;
55 Вызывает UpdatedModel.ForEachSubobject(Object, [&bContainsAnyChildInModel](const FSoftObjectPath& Child) { bContainsAnyChildInModel = true; return EBreakBehavior::Break; })
61 Если (bIsContainedInModel || bContainsAnyChildInModel)
63   Вызывает OnHierarchyNeedsRefreshDelegate.Broadcast()
```

<a id="sym-148904"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnObjectTransacted::__anon48979e5e0202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.cpp, строка 56 · function

```
UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnObjectTransacted::__anon48979e5e0202(const FSoftObjectPath& Child)
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — [&bContainsAnyChildInModel]
57 Записывает в bContainsAnyChildInModel значение true
58 Возвращает EBreakBehavior::Break
```

<a id="sym-148905"></a>

## UE::ConcertClientSharedSlate::FPropertyFilterBase::PassesFilter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFilterBase.h, строка 26 · function

```
bool UE::ConcertClientSharedSlate::FPropertyFilterBase::PassesFilter(const ConcertSharedSlate::FPropertyData & InItem) const
```

Возвращает результат MatchesFilteredForProperty с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает MatchesFilteredForProperty(InItem)
```

<a id="sym-148906"></a>

## UE::ConcertClientSharedSlate::FPropertyFilterBase::OnChanged

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFilterBase.h, строка 30 · function

```
FChangedEvent & UE::ConcertClientSharedSlate::FPropertyFilterBase::OnChanged()
```

Границы Ctags · строки 30–30

```
30 Возвращает ChangedEventDelegate
```

<a id="sym-148907"></a>

## UE::ConcertClientSharedSlate::FPropertyFilterBase::MatchesFilteredForProperty

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFilterBase.h, строка 39 · prototype

```
bool UE::ConcertClientSharedSlate::FPropertyFilterBase::MatchesFilteredForProperty(const ConcertSharedSlate::FPropertyData & InItem) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-148908"></a>

## UE::ConcertClientSharedSlate::FPropertyFilter_ByPropertyType::MatchesFilteredForProperty

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFilter_ByPropertyType.cpp, строка 12 · function

```
bool UE::ConcertClientSharedSlate::FPropertyFilter_ByPropertyType::MatchesFilteredForProperty(const ConcertSharedSlate::FPropertyData & InItem) const
```

AST · строки 12–22

```
14 Объявляет — UClass* Class = InItem.GetOwningClassPtr().LoadSynchronous();
15 Если (!Class)
17   Возвращает false
20 Объявляет — const FProperty* Property = ConcertSyncCore::PropertyChain::ResolveProperty(*Class, InItem.GetProperty());
21 Возвращает Property && AllowedClasses.Contains(Property->GetClass())
```

<a id="sym-148909"></a>

## UE::ConcertClientSharedSlate::FPropertyFilter_ByPropertyType::FPropertyFilter_ByPropertyType

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFilter_ByPropertyType.h, строка 20 · function

```
UE::ConcertClientSharedSlate::FPropertyFilter_ByPropertyType::FPropertyFilter_ByPropertyType(TSet<FFieldClass * > AllowedClasses)
```

AST · строки 20–22

```
21 Инициализирует — : AllowedClasses(MoveTemp(AllowedClasses))
22 Пустое тело функции.
```

<a id="sym-148910"></a>

## UE::ConcertClientSharedSlate::FPropertyFilter_ByPropertyType::MatchesFilteredForProperty

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFilter_ByPropertyType.h, строка 32 · prototype

```
bool UE::ConcertClientSharedSlate::FPropertyFilter_ByPropertyType::MatchesFilteredForProperty(const ConcertSharedSlate::FPropertyData & InItem) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148908)

Комментарий исходника

```
~ Begin FPropertyFilterBase Interface
```

<a id="sym-148911"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::FPropertyFrontendFilter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 17 · function

```
UE::ConcertClientSharedSlate::FPropertyFrontendFilter::FPropertyFrontendFilter(TSharedRef<FFilterCategory> InCategory,FText DisplayName,FText Tooltip=FText::GetEmpty ())
```

AST · строки 17–21

```
18 Инициализирует — : FFilterBase(MoveTemp(InCategory)) , DisplayName(MoveTemp(DisplayName)) , Tooltip(MoveTemp(Tooltip))
21 Пустое тело функции.
```

<a id="sym-148912"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 24 · function

```
FString UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetName() const
```

Возвращает результат DisplayName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает DisplayName.ToString()
```

<a id="sym-148913"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 25 · function

```
FText UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetDisplayName() const
```

AST · строки 25–25

```
25 Возвращает DisplayName
```

<a id="sym-148914"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetToolTipText

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 26 · function

```
FText UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetToolTipText() const
```

AST · строки 26–26

```
26 Возвращает Tooltip
```

<a id="sym-148915"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetColor

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 27 · function

```
FLinearColor UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.6f, 0.6f, 0.6f, 0.6f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FLinearColor(0.6f, 0.6f, 0.6f, 0.6f)
```

<a id="sym-148916"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetIconName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 28 · function

```
FName UE::ConcertClientSharedSlate::FPropertyFrontendFilter::GetIconName() const
```

AST · строки 28–28

```
28 Возвращает NAME_None
```

<a id="sym-148917"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::IsInverseFilter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 29 · function

```
bool UE::ConcertClientSharedSlate::FPropertyFrontendFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-148918"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::ActiveStateChanged

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 30 · function

```
void UE::ConcertClientSharedSlate::FPropertyFrontendFilter::ActiveStateChanged(bool bActive)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-148919"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::ModifyContextMenu

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 31 · function

```
void UE::ConcertClientSharedSlate::FPropertyFrontendFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-148920"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::SaveSettings

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 32 · function

```
void UE::ConcertClientSharedSlate::FPropertyFrontendFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-148921"></a>

## UE::ConcertClientSharedSlate::FPropertyFrontendFilter::LoadSettings

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 33 · function

```
void UE::ConcertClientSharedSlate::FPropertyFrontendFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-148922"></a>

## UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 49 · function

```
UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter(TSharedRef<FFilterCategory> InCategory,FText DisplayName,TArg &&...Arg)
```

AST · строки 49–57

```
50 Инициализирует — : FPropertyFrontendFilter(MoveTemp(InCategory), MoveTemp(DisplayName)) , FilterImplementation(Forward<TArg>(Arg)...)
53 Вызывает FilterImplementation.OnChanged().AddLambda([this]() { FPropertyFrontendFilter::BroadcastChangedEvent(); })
```

<a id="sym-148923"></a>

## UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter::__anon36178a330102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 54 · function

```
UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter::__anon36178a330102()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [this]
55 Вызывает FPropertyFrontendFilter::BroadcastChangedEvent()
```

<a id="sym-148924"></a>

## UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 60 · function

```
UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter(TSharedRef<FFilterCategory> InCategory,FText DisplayName,FText Tooltip,TArg &&...Arg)
```

AST · строки 60–68

```
61 Инициализирует — : FPropertyFrontendFilter(MoveTemp(InCategory), MoveTemp(DisplayName), MoveTemp(Tooltip)) , FilterImplementation(Forward<TArg>(Arg)...)
64 Вызывает FilterImplementation.OnChanged().AddLambda([this]() { FPropertyFrontendFilter::BroadcastChangedEvent(); })
```

<a id="sym-148925"></a>

## UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter::__anon36178a330202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 65 · function

```
UE::ConcertClientSharedSlate::TPropertyFrontendFilter::TPropertyFrontendFilter::__anon36178a330202()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this]
66 Вызывает FPropertyFrontendFilter::BroadcastChangedEvent()
```

<a id="sym-148926"></a>

## UE::ConcertClientSharedSlate::TPropertyFrontendFilter::PassesFilter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/PropertyFrontendFilter.h, строка 70 · function

```
bool UE::ConcertClientSharedSlate::TPropertyFrontendFilter::PassesFilter(const ConcertSharedSlate::FPropertyData & InItem) const
```

Возвращает результат FilterImplementation.PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FilterImplementation.PassesFilter(InItem)
```

<a id="sym-148927"></a>

## UE::ConcertClientSharedSlate::SReplicationFilterBar::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 24 · function

```
UE::ConcertClientSharedSlate::SReplicationFilterBar::SLATE_BEGIN_ARGS(SReplicationFilterBar)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-148928"></a>

## UE::ConcertClientSharedSlate::SReplicationFilterBar::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 26 · function

```
UE::ConcertClientSharedSlate::SReplicationFilterBar::SLATE_EVENT(FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 26–38

```
31 Вызывает Super::Construct( Super::FArguments() .FilterPillStyle(EFilterPillStyle::Basic) .CustomFilters(MoveTemp(AllFilters)) .OnFilterChanged(InArgs._OnFilterChanged) .UseSectionsForCategories(true) )
```

<a id="sym-148929"></a>

## UE::ConcertClientSharedSlate::SReplicationFilterBar::SetFilterVisuallyEnabled

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 43 · function

```
void UE::ConcertClientSharedSlate::SReplicationFilterBar::SetFilterVisuallyEnabled(const SFilteredPropertyTreeView::FFilterRef & Filter,bool bEnabled)
```

AST · строки 43–53

```
45 Объявляет — const TSharedRef<SFilter>* FilterWidget = Filters.FindByPredicate([&Filter](const TSharedRef<SFilter>& FilterWidget) { return FilterWidget->GetFrontendFilter() == Filter; });
49 Если (ensure(FilterWidget))
51   Вызывает FilterWidget->Get().SetEnabled(bEnabled)
```

<a id="sym-148930"></a>

## UE::ConcertClientSharedSlate::SReplicationFilterBar::SetFilterVisuallyEnabled::__anond75c03550102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 46 · function

```
UE::ConcertClientSharedSlate::SReplicationFilterBar::SetFilterVisuallyEnabled::__anond75c03550102(const TSharedRef<SFilter>& FilterWidget)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [&Filter]
47 Возвращает FilterWidget->GetFrontendFilter() == Filter
```

<a id="sym-148931"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::Construct

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 56 · function

```
void UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::Construct(const FArguments & InArgs,FFilterablePropertyTreeViewParams Params)
```

AST · строки 56–96

```
58 Объявляет — const FBuildFilterBarResult Filters = BuildFilterBar();
60 Объявляет — using namespace UE::ConcertSharedSlate;
61 Объявляет — FCreatePropertyTreeViewParams TreeViewParams { .PropertyColumns = MoveTemp(Params.AdditionalPropertyColumns), .FilterItem = FFilterPropertyData::CreateSP(this, &SFilteredPropertyTreeView::PassesFilters), .CreateCategoryRow = MoveTemp(Params.CreateCategoryRow), .PrimaryPropertySort = Params.PrimaryPropertySort, .SecondaryPropertySort = Params.SecondaryPropertySort };
69 Записывает в TreeViewParams.LeftOfPropertySearchBar.Widget значение SBasicFilterBar<const FPropertyData&>::MakeAddFilterButton(FilterBar.ToSharedRef())
70 Записывает в TreeViewParams.RowBelowSearchBar.Widget значение FilterBar.ToSharedRef()
71 Записывает в TreeViewParams.NoItemsContent.Widget значение SNew(STextBlock).Text(LOCTEXT("AllFitlered", "All properties filtered."))
73 Записывает в ExtendedTreeView значение CreateSearchablePropertyTreeView(MoveTemp(TreeViewParams))
75 Операция — ChildSlot [ ExtendedTreeView->GetWidget() ]
82 Перебор — for (const FFilterRef& Filter : Filters.DisabledByDefault)
84   Вызывает FilterBar->SetFilterCheckState(Filter, ECheckBoxState::Unchecked)
87 Перебор — for (const FFilterRef& Filter : Filters.EnabledByDefault)
90   Вызывает FilterBar->SetFilterCheckState(Filter, ECheckBoxState::Checked)
92   Вызывает FilterBar->SetFrontendFilterActive(Filter, true)
94   Вызывает FilterBar->SetFilterVisuallyEnabled(Filter, true)
```

<a id="sym-148932"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::BuildFilterBar

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 98 · function

```
SFilteredPropertyTreeView::FBuildFilterBarResult UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::BuildFilterBar()
```

AST · строки 98–141

```
100 Объявляет — TSharedRef<FFilterCategory> CommonCategory = MakeShared<FFilterCategory>( LOCTEXT("CommonCategory.Name", "Common"), LOCTEXT("CommonCategory.ToolTip", "Include commonly replicated properties.") );
104 Объявляет — TSharedRef<FFilterCategory> UncommonCategory = MakeShared<FFilterCategory>( LOCTEXT("UncommonCategory.Advanced", "Uncommon"), LOCTEXT("UncommonCategory.ToolTip", "Include uncommonly replicated properties.") );
109 Объявляет — FBuildFilterBarResult Result;
110 Операция — using FFrontendFilter = TPropertyFrontendFilter<FPropertyFilter_ByPropertyType>;
112 Записывает в Result.DisabledByDefault значение { // Ordering matters for the drop-down menu next to settings // Common MakeShared<FFrontendFilter>(CommonCategory, LOCTEXT("Ints", "Integer"), LOCTEXT("Ints.Tooltip", "Includes: uint16, uint32, uint64, int16, int32, int64"), TSet<FFieldClass*>{ FUInt16Property::StaticClass(), FUInt32Property::StaticClass(), FUInt64Property::StaticClass(), FInt16Property::StaticClass(), FIntProperty::StaticClass(), FInt64Property::StaticClass() }), MakeShared<FFrontendFilter>(CommonCategory, LOCTEXT("Floats", "Float"), LOCTEXT("Floats.Tooltip", "Includes: float, double"), TSet<FFieldClass*>{ FFloatProperty::StaticClass(), FDoubleProperty::StaticClass() }), MakeShared<FFrontendFilter>(CommonCategory, LOCTEXT("Struct", "Struct"), TSet<FFieldClass*>{ FStructProperty::StaticClass() }), MakeShared<FFrontendFilter>(CommonCategory, LOCTEXT("Containers", "Containers"), LOCTEXT("Containers.Tooltip", "Includes: array, set, map"), TSet<FFieldClass*>{ FArrayProperty::StaticClass(), FSetProperty::StaticClass(), FMapProperty::StaticClass() }), // Uncommon MakeShared<FFrontendFilter>(UncommonCategory, LOCTEXT("Bool", "Boolean"), TSet<FFieldClass*>{ FBoolProperty::StaticClass() }), MakeShared<FFrontendFilter>(UncommonCategory, LOCTEXT("Enum", "Enum"), TSet<FFieldClass*>{ FEnumProperty::StaticClass(), FByteProperty::StaticClass() }), MakeShared<FFrontendFilter>(UncommonCategory, LOCTEXT("Text", "Text"), LOCTEXT("Text.Tooltip", "Includes: FName, FString, FText"), TSet<FFieldClass*>{ FNameProperty::StaticClass(), FStrProperty::StaticClass(), FTextProperty::StaticClass() }), MakeShared<FFrontendFilter>(UncommonCategory, LOCTEXT("SoftPtr", "Soft Ptr"), TSet<FFieldClass*>{ FSoftObjectProperty::StaticClass() }), }
128 Записывает в Result.EnabledByDefault значение { // We'll not enable any filters by default because that's the default for other places in the engine, like the Content Browser, too }
133 Объявляет — TArray<FFilterRef> AllFilters;
134 Вызывает AllFilters.Append(Result.EnabledByDefault)
135 Вызывает AllFilters.Append(Result.DisabledByDefault)
137 Записывает в FilterBar значение SNew(SReplicationFilterBar, MoveTemp(AllFilters)) .OnFilterChanged(this, &SFilteredPropertyTreeView::RequestRefilter)
140 Возвращает Result
```

<a id="sym-148933"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesFilters

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 143 · function

```
ConcertSharedSlate::EFilterResult UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesFilters(const ConcertSharedSlate::FPropertyData & ReplicatedPropertyData) const
```

AST · строки 143–148

```
145 Объявляет — const bool bPassesFilter = FilterBar->GetAllActiveFilters()->Num() == 0 // Return all items when none enabled || PassesAnyFilters(ReplicatedPropertyData);
147 Возвращает bPassesFilter ? ConcertSharedSlate::EFilterResult::PassesFilter : ConcertSharedSlate::EFilterResult::DoesNotPassFilter
```

<a id="sym-148934"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesAnyFilters

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.cpp, строка 150 · function

```
bool UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesAnyFilters(const ConcertSharedSlate::FPropertyData & ReplicatedPropertyData) const
```

AST · строки 150–161

```
152 Объявляет — TSharedPtr<TFilterCollection<const ConcertSharedSlate::FPropertyData&>> FilterCollection = FilterBar->GetAllActiveFilters();
153 Перебор — for (const TSharedPtr<IFilter<const ConcertSharedSlate::FPropertyData&>>& Filter : *FilterCollection.Get())
155   Если (Filter->PassesFilter(ReplicatedPropertyData))
157     Возвращает true
160 Возвращает false
```

<a id="sym-148935"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 32 · function

```
UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::SLATE_BEGIN_ARGS(SFilteredPropertyTreeView)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-148936"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 34 · prototype

```
UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-148937"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RefreshPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 39 · function

```
void UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RefreshPropertyData(const TArray<ConcertSharedSlate::FPropertyAssignmentEntry> & Entries,bool bCanReuseExistingRowItems)
```

Передаёт управление ExtendedTreeView->RefreshPropertyData с аргументами Entries, bCanReuseExistingRowItems. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ExtendedTreeView->RefreshPropertyData(Entries, bCanReuseExistingRowItems)
```

<a id="sym-148938"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RequestRefilter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 43 · function

```
void UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RequestRefilter() const
```

Передаёт управление ExtendedTreeView->RequestRefilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает ExtendedTreeView->RequestRefilter()
```

<a id="sym-148939"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 44 · function

```
void UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RequestResortForColumn(const FName & ColumnId)
```

Передаёт управление ExtendedTreeView->RequestResortForColumn с аргументами ColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает ExtendedTreeView->RequestResortForColumn(ColumnId)
```

<a id="sym-148940"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RequestScrollIntoView

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 45 · function

```
void UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::RequestScrollIntoView(const FConcertPropertyChain & PropertyChain)
```

Передаёт управление ExtendedTreeView->RequestScrollIntoView с аргументами PropertyChain. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает ExtendedTreeView->RequestScrollIntoView(PropertyChain)
```

<a id="sym-148941"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 46 · function

```
TSharedRef<SWidget> UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает SharedThis(this)
```

<a id="sym-148942"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::BuildFilterBar

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 62 · prototype

```
FBuildFilterBarResult UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::BuildFilterBar()
```

[Разбор связанной реализации](symbols-0149.md#sym-148932)

Комментарий исходника

```
Build the filter bar and returns the filters that should be active by default.
```

<a id="sym-148943"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesFilters

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 65 · prototype

```
ConcertSharedSlate::EFilterResult UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesFilters(const ConcertSharedSlate::FPropertyData & ReplicatedPropertyData) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148933)

Комментарий исходника

```
Runs all filters through this item
```

<a id="sym-148944"></a>

## UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesAnyFilters

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/PropertyTree/SFilteredPropertyTreeView.h, строка 66 · prototype

```
bool UE::ConcertClientSharedSlate::SFilteredPropertyTreeView::PassesAnyFilters(const ConcertSharedSlate::FPropertyData & ReplicatedPropertyData) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148934)

<a id="sym-148945"></a>

## UE::ConcertClientSharedSlate::ForEachObjectInOperation

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.cpp, строка 18 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,UObject * > void UE::ConcertClientSharedSlate::ForEachObjectInOperation(const TSharedPtr<FDragDropOperation> & InOperation,TCallback && Callback)
```

AST · строки 18–72

```
20 Если (!InOperation || !InOperation.IsValid())
22   Завершает вызов без значения
25 Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag = nullptr;
26 Объявляет — TSharedPtr<FFolderDragDropOp> FolderDrag = nullptr;
28 Если (InOperation->IsOfType<FActorDragDropOp>())
30   Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(InOperation)
32 Иначе
32   Если (InOperation->IsOfType<FFolderDragDropOp>())
34     Записывает в FolderDrag значение StaticCastSharedPtr<FFolderDragDropOp>(InOperation)
36   Иначе
36     Если (InOperation->IsOfType<FCompositeDragDropOp>())
38       Если (const TSharedPtr<FCompositeDragDropOp> CompositeDrag = StaticCastSharedPtr<FCompositeDragDropOp>(InOperation))
40         Записывает в ActorDrag значение CompositeDrag->GetSubOp<FActorDragDropOp>()
41         Записывает в FolderDrag значение CompositeDrag->GetSubOp<FFolderDragDropOp>()
45 Если (ActorDrag)
47   Перебор — for (TWeakObjectPtr<AActor> WeakActor : ActorDrag->Actors)
49     Если (AActor* Actor = WeakActor.Get())
51       Если (Callback(Actor) == EBreakBehavior::Break)
53         Завершает вызов без значения
59 Если (FolderDrag)
61   Объявляет — TArray<AActor*> FolderActors;
62   Вызывает FActorFolders::GetActorsFromFolders(*GWorld, FolderDrag->Folders, FolderActors)
64   Перебор — for (AActor* ActorInFolder : FolderActors)
66     Если (Callback(ActorInFolder) == EBreakBehavior::Break)
68       Завершает вызов без значения
```

<a id="sym-148946"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::Construct

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.cpp, строка 77 · function

```
void UE::ConcertClientSharedSlate::SReplicationDropArea::Construct(const FArguments & InArgs)
```

AST · строки 77–92

```
79 Записывает в HandleDroppedObjectsDelegate значение InArgs._HandleDroppedObjects
80 Записывает в CanDropObjectDelegate значение InArgs._CanDropObject
82 Операция — ChildSlot [ SNew(SDropTarget) .OnDropped(this, &SReplicationDropArea::OnDragDropTarget) .OnAllowDrop(this, &SReplicationDropArea::CanDragDropTarget) .OnIsRecognized(this, &SReplicationDropArea::CanDragDropTarget) [ InArgs._Content.Widget ] ]
```

<a id="sym-148947"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::OnDragDropTarget

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.cpp, строка 94 · function

```
FReply UE::ConcertClientSharedSlate::SReplicationDropArea::OnDragDropTarget(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent) const
```

AST · строки 94–112

```
96 Объявляет — TArray<UObject*> AllowedDroppedObjects;
97 Вызывает ForEachObjectInOperation(DragDropEvent.GetOperation(), [this, &AllowedDroppedObjects](UObject* Object) { if (CanDrop(Object)) { AllowedDroppedObjects.Add(Object); } return EBreakBehavior::Continue; })
106 Если (ensure(!AllowedDroppedObjects.IsEmpty()))
108   Вызывает HandleDroppedObjectsDelegate.Execute(AllowedDroppedObjects)
111 Возвращает FReply::Handled()
```

<a id="sym-148948"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::OnDragDropTarget::__anone15dc35a0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.cpp, строка 98 · function

```
UE::ConcertClientSharedSlate::SReplicationDropArea::OnDragDropTarget::__anone15dc35a0102(UObject* Object)
```

Лямбда AST · строки 98–104

```
97 Захват лямбды — [this, &AllowedDroppedObjects]
99 Если (CanDrop(Object))
101   Вызывает AllowedDroppedObjects.Add(Object)
103 Возвращает EBreakBehavior::Continue
```

<a id="sym-148949"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::CanDragDropTarget

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.cpp, строка 114 · function

```
bool UE::ConcertClientSharedSlate::SReplicationDropArea::CanDragDropTarget(TSharedPtr<FDragDropOperation> InOperation) const
```

AST · строки 114–123

```
116 Объявляет — bool bCanHandle = false;
117 Вызывает ForEachObjectInOperation(InOperation, [this, &bCanHandle](UObject* Object) { bCanHandle = CanDrop(Object); return bCanHandle ? EBreakBehavior::Break : EBreakBehavior::Continue; })
122 Возвращает bCanHandle
```

<a id="sym-148950"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::CanDragDropTarget::__anone15dc35a0202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.cpp, строка 118 · function

```
UE::ConcertClientSharedSlate::SReplicationDropArea::CanDragDropTarget::__anone15dc35a0202(UObject* Object)
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [this, &bCanHandle]
119 Записывает в bCanHandle значение CanDrop(Object)
120 Возвращает bCanHandle ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-148951"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::CanDrop

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.cpp, строка 125 · function

```
bool UE::ConcertClientSharedSlate::SReplicationDropArea::CanDrop(UObject * Object) const
```

AST · строки 125–128

```
127 Возвращает Object && (!CanDropObjectDelegate.IsBound() || CanDropObjectDelegate.Execute(*Object))
```

<a id="sym-148952"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.h, строка 17 · function

```
UE::ConcertClientSharedSlate::SReplicationDropArea::SLATE_BEGIN_ARGS(SReplicationDropArea)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-148953"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.h, строка 19 · prototype

```
UE::ConcertClientSharedSlate::SReplicationDropArea::SLATE_EVENT(FDragDropReplicatableObject,HandleDroppedObjects)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Required. Responds to objects being dropped into the replication outliner.
```

<a id="sym-148954"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::OnDragDropTarget

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.h, строка 35 · prototype

```
FReply UE::ConcertClientSharedSlate::SReplicationDropArea::OnDragDropTarget(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148947)

<a id="sym-148955"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::CanDragDropTarget

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.h, строка 36 · prototype

```
bool UE::ConcertClientSharedSlate::SReplicationDropArea::CanDragDropTarget(TSharedPtr<FDragDropOperation> InOperation) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148949)

<a id="sym-148956"></a>

## UE::ConcertClientSharedSlate::SReplicationDropArea::CanDrop

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Editor/View/SReplicationDropArea.h, строка 39 · prototype

```
bool UE::ConcertClientSharedSlate::SReplicationDropArea::CanDrop(UObject * Object) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148951)

Комментарий исходника

```
@return Whether Object can be dropped.
```

<a id="sym-148957"></a>

## UE::ConcertClientSharedSlate::Private::FindSubobjectDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ObjectNameUtils.cpp, строка 15 · function

```
FText UE::ConcertClientSharedSlate::Private::FindSubobjectDisplayName(const UObject & Subbject,AActor & OwningActor)
```

AST · строки 15–33

```
17 Объявляет — USubobjectDataSubsystem* SubobjectDataSubsystem = USubobjectDataSubsystem::Get();
18 Объявляет — TArray<FSubobjectDataHandle> Handles;
19 Вызывает SubobjectDataSubsystem->GatherSubobjectData(&OwningActor, Handles)
21 Перебор — for (const FSubobjectDataHandle& Handle : Handles)
23   Объявляет — const FSubobjectData* SubobjectData = Handle.GetData();
24   Объявляет — const UObject* Object = SubobjectData->FindComponentInstanceInActor(&OwningActor);
25   Если (Object == &Subbject)
27     Объявляет — constexpr bool bShowNativeComponentNames = false;
28     Возвращает FText::FromString(SubobjectData->GetDisplayString(bShowNativeComponentNames))
32 Возвращает FText::GetEmpty()
```

<a id="sym-148958"></a>

## UE::ConcertClientSharedSlate::GetObjectDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/ObjectNameUtils.cpp, строка 36 · function

```
FText UE::ConcertClientSharedSlate::GetObjectDisplayName(const TSoftObjectPtr<> & ObjectPath)
```

AST · строки 36–58

```
38 Если (UObject* ResolvedObject = ObjectPath.Get())
41   Если (const AActor* AsActor = Cast<AActor>(ResolvedObject))
43     Возвращает FText::FromString(AsActor->GetActorLabel())
47   Объявляет — AActor* OwningActor = ResolvedObject->GetTypedOuter<AActor>();
48   Объявляет — const FText FoundSubobjectName = OwningActor ? Private::FindSubobjectDisplayName(*ResolvedObject, *OwningActor) : FText::GetEmpty();
49   Если (!FoundSubobjectName.IsEmpty())
51     Возвращает FoundSubobjectName
54   Возвращает FText::FromString(ResolvedObject->GetName())
57 Возвращает FText::FromString(ConcertSyncCore::ExtractObjectNameFromPath(ObjectPath.GetUniqueID()))
```

<a id="sym-148959"></a>

## UE::ConcertSharedSlate::DefaultSubobjects::InternalAddAdditionalObjectsFromSettings

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertPerClassSubobjectMatchingRules.cpp, строка 9 · function

```
void UE::ConcertSharedSlate::DefaultSubobjects::InternalAddAdditionalObjectsFromSettings(UClass & StartClass,const FConcertPerClassSubobjectMatchingRules & Settings,const UObject & AddedObject,TFunctionRef<EBreakBehavior (UObject &)> OnSubobjectMatched)
```

AST · строки 9–40

```
12 Объявляет — UClass* Current = &StartClass;
13 Объявляет — const FConcertInheritableSubobjectMatchingRules* DefaultSubobjects = nullptr;
14 Цикл — for (; Current && !DefaultSubobjects; Current = Current->GetSuperClass())
16   Записывает в DefaultSubobjects значение Settings.SubobjectMatchingRules.Find(Current)
17   Если (!DefaultSubobjects)
19     Переходит к следующей итерации — continue;
22   Объявляет — EBreakBehavior BreakResult = EBreakBehavior::Continue;
23   Вызывает DefaultSubobjects->MatchToSubobjectsBreakable(AddedObject, [&OnSubobjectMatched, &BreakResult](UObject& Object) { BreakResult = OnSubobjectMatched(Object); return BreakResult; })
28   Если (BreakResult == EBreakBehavior::Break)
30     Завершает вызов без значения
34   Если (UClass* Parent = Current->GetSuperClass() ; Parent && DefaultSubobjects->bInheritFromBase)
37     Вызывает InternalAddAdditionalObjectsFromSettings(*Parent, Settings, AddedObject, OnSubobjectMatched)
```

<a id="sym-148960"></a>

## UE::ConcertSharedSlate::DefaultSubobjects::InternalAddAdditionalObjectsFromSettings::__anon0fe1e5210102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertPerClassSubobjectMatchingRules.cpp, строка 24 · function

```
UE::ConcertSharedSlate::DefaultSubobjects::InternalAddAdditionalObjectsFromSettings::__anon0fe1e5210102(UObject& Object)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [&OnSubobjectMatched, &BreakResult]
25 Записывает в BreakResult значение OnSubobjectMatched(Object)
26 Возвращает BreakResult
```

<a id="sym-148961"></a>

## FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursivelyBreakable

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertPerClassSubobjectMatchingRules.cpp, строка 43 · function

```
void FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursivelyBreakable(const UObject & Object,TFunctionRef<EBreakBehavior (UObject &)> OnSubobjectMatched) const
```

AST · строки 43–47

```
45 Вызывает checkf(!Object.IsA<UClass>(), TEXT("Pass in the UObject instanced directly, not its class!"))
46 Вызывает UE::ConcertSharedSlate::DefaultSubobjects::InternalAddAdditionalObjectsFromSettings(*Object.GetClass(), *this, Object, OnSubobjectMatched)
```

<a id="sym-148962"></a>

## UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertStreamObjectAutoBindingRules.cpp, строка 13 · function

```
void UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection(TFunctionRef<void (FConcertPropertyChain && Chain)> Callback,const FConcertDefaultPropertySelection & Selection,UStruct & Class)
```

AST · строки 13–50

```
16 Объявляет — TArray<TArray<FName>> Paths;
17 Вызывает Paths.Reserve(Selection.DefaultSelectedProperties.Num())
18 Перебор — for (const FString& StringPath : Selection.DefaultSelectedProperties)
20   Объявляет — TArray<FString> Parts;
21   Вызывает StringPath.ParseIntoArray(Parts, TEXT("."))
22   Объявляет — TArray<FName> NameArray;
23   Вызывает Algo::Transform(Parts, NameArray, [](const FString& String){ return *String; })
24   Вызывает Paths.Emplace(MoveTemp(NameArray))
28 Объявляет — using namespace ConcertSyncCore::PropertyChain;
29 Вызывает BulkConstructConcertChainsFromPaths(Class, Paths.Num(), [&Callback, &Paths](const FArchiveSerializedPropertyChain& Chain, const FProperty& LeafProperty) { const int32 IndexOfMatches = Algo::IndexOfByPredicate(Paths, [&Chain, &LeafProperty](const TArray<FName>& Path){ return DoPathAndChainsMatch(Path, Chain, LeafProperty); }); const bool bMatches = IndexOfMatches != INDEX_NONE; if (bMatches) { Callback(FConcertPropertyChain(&Chain, LeafProperty)); Paths.RemoveAtSwap(IndexOfMatches); } return bMatches; })
42 Перебор — for (const TArray<FName>& Path : Paths)
44   Вызывает UE_LOGF(LogConcert, Warning, "Path %ls was unmatched. Fix your settings for class %ls.", *FString::JoinBy(Path, TEXT("."), [](const FName& Name){ return Name.ToString(); }), *Class.GetName() )
```

<a id="sym-148963"></a>

## UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertStreamObjectAutoBindingRules.cpp, строка 23 · function

```
UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0102(const FString& String)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — []
23 Возвращает *String
```

<a id="sym-148964"></a>

## UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertStreamObjectAutoBindingRules.cpp, строка 30 · function

```
UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0202(const FArchiveSerializedPropertyChain& Chain, const FProperty& LeafProperty)
```

Лямбда AST · строки 30–39

```
29 Захват лямбды — [&Callback, &Paths]
31 Объявляет — const int32 IndexOfMatches = Algo::IndexOfByPredicate(Paths, [&Chain, &LeafProperty](const TArray<FName>& Path){ return DoPathAndChainsMatch(Path, Chain, LeafProperty); });
32 Объявляет — const bool bMatches = IndexOfMatches != INDEX_NONE;
33 Если (bMatches)
35   Вызывает Callback(FConcertPropertyChain(&Chain, LeafProperty))
36   Вызывает Paths.RemoveAtSwap(IndexOfMatches)
38 Возвращает bMatches
```

<a id="sym-148965"></a>

## UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0202::__anon5e7fe98f0302

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertStreamObjectAutoBindingRules.cpp, строка 31 · function

```
UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0202::__anon5e7fe98f0302(const TArray<FName>& Path)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [&Chain, &LeafProperty]
31 Возвращает DoPathAndChainsMatch(Path, Chain, LeafProperty)
```

<a id="sym-148966"></a>

## UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0402

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertStreamObjectAutoBindingRules.cpp, строка 46 · function

```
UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection::__anon5e7fe98f0402(const FName& Name)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает Name.ToString()
```

<a id="sym-148967"></a>

## FConcertStreamObjectAutoBindingRules::AddDefaultPropertiesFromSettings

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertStreamObjectAutoBindingRules.cpp, строка 53 · function

```
void FConcertStreamObjectAutoBindingRules::AddDefaultPropertiesFromSettings(UClass & Class,TFunctionRef<void (FConcertPropertyChain && Chain)> Callback) const
```

AST · строки 53–74

```
56 Объявляет — UClass* Current = &Class;
57 Объявляет — const FConcertDefaultPropertySelection* DefaultProperties = nullptr;
58 Цикл — for (; Current && !DefaultProperties; Current = Current->GetSuperClass())
60   Записывает в DefaultProperties значение DefaultPropertySelection.Find(Current)
61   Если (!DefaultProperties)
63     Переходит к следующей итерации — continue;
66   Вызывает UE::ConcertSharedSlate::DefaultProperties::ApplyDefaultPropertySelection(Callback, *DefaultProperties, *Current)
68   Если (UClass* Parent = Current->GetSuperClass() ; Parent && DefaultProperties->bInheritFromBase)
71     Вызывает AddDefaultPropertiesFromSettings(*Parent, Callback)
```

<a id="sym-148968"></a>

## UE::ConcertSharedSlate::MatchesAnyRegex

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertSubobjectMatchingRules.cpp, строка 13 · function

```
bool UE::ConcertSharedSlate::MatchesAnyRegex(const FString & Input,const TSet<FString> & AllRegex)
```

AST · строки 13–26

```
15 Перебор — for (const FString& RegexString : AllRegex)
17   Объявляет — const FRegexPattern Pattern(RegexString);
18   Объявляет — FRegexMatcher Matcher(Pattern, Input);
19   Если (Matcher.FindNext())
21     Возвращает true
25 Возвращает false
```

<a id="sym-148969"></a>

## FConcertSubobjectMatchingRules::MatchToSubobjectsBreakable

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertSubobjectMatchingRules.cpp, строка 29 · function

```
void FConcertSubobjectMatchingRules::MatchToSubobjectsBreakable(const UObject & AddedObject,TFunctionRef<EBreakBehavior (UObject &)> OnSubobjectMatched) const
```

AST · строки 29–69

```
32 Вызывает ForEachObjectWithOuterBreakable(&AddedObject, [this, &OnSubobjectMatched](UObject* Subobject) { // Has exclusion regex? const bool bShouldExclude = UE::ConcertSharedSlate::MatchesAnyRegex(Subobject->GetName(), ExcludeSubobjectRegex); if (bShouldExclude) { return true; } // Was told to add all UActorComponents? const bool bIncludeAllSubobjects = IncludeAllOption == EConcertIncludeAllSubobjectsType::AllSubobjects; const bool bIncludeDueToComponent = Subobject->IsA(UActorComponent::StaticClass()) && IncludeAllOption == EConcertIncludeAllSubobjectsType::AllComponents; if (bIncludeAllSubobjects || bIncludeDueToComponent) { return OnSubobjectMatched(*Subobject) == EBreakBehavior::Break; } // Has configured class? UClass* CurrentClass = Subobject->GetClass(); for (; CurrentClass; CurrentClass = CurrentClass->GetSuperClass()) { if (IncludeClasses.Contains(Subobject->GetClass())) { return OnSubobjectMatched(*Subobject) == EBreakBehavior::Break; } } // Has inclusion regex? const bool bShouldIncludeByRegex = UE::ConcertSharedSlate::MatchesAnyRegex(Subobject->GetName(), IncludeSubobjectRegex); if (bShouldIncludeByRegex) { return OnSubobjectMatched(*Subobject) == EBreakBehavior::Break; } return true; }, EGetObjectsFlags::None, RF_MirroredGarbage)
```

<a id="sym-148970"></a>

## FConcertSubobjectMatchingRules::MatchToSubobjectsBreakable::__anone848fa240102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Private/Replication/Settings/ConcertSubobjectMatchingRules.cpp, строка 33 · function

```
FConcertSubobjectMatchingRules::MatchToSubobjectsBreakable::__anone848fa240102(UObject* Subobject)
```

Лямбда AST · строки 33–68

```
32 Захват лямбды — [this, &OnSubobjectMatched]
35 Объявляет — const bool bShouldExclude = UE::ConcertSharedSlate::MatchesAnyRegex(Subobject->GetName(), ExcludeSubobjectRegex);
36 Если (bShouldExclude)
38   Возвращает true
42 Объявляет — const bool bIncludeAllSubobjects = IncludeAllOption == EConcertIncludeAllSubobjectsType::AllSubobjects;
43 Объявляет — const bool bIncludeDueToComponent = Subobject->IsA(UActorComponent::StaticClass()) && IncludeAllOption == EConcertIncludeAllSubobjectsType::AllComponents;
45 Если (bIncludeAllSubobjects || bIncludeDueToComponent)
47   Возвращает OnSubobjectMatched(*Subobject) == EBreakBehavior::Break
51 Объявляет — UClass* CurrentClass = Subobject->GetClass();
52 Цикл — for (; CurrentClass; CurrentClass = CurrentClass->GetSuperClass())
54   Если (IncludeClasses.Contains(Subobject->GetClass()))
56     Возвращает OnSubobjectMatched(*Subobject) == EBreakBehavior::Break
61 Объявляет — const bool bShouldIncludeByRegex = UE::ConcertSharedSlate::MatchesAnyRegex(Subobject->GetName(), IncludeSubobjectRegex);
62 Если (bShouldIncludeByRegex)
64   Возвращает OnSubobjectMatched(*Subobject) == EBreakBehavior::Break
67 Возвращает true
```

<a id="sym-148971"></a>

## ConcertClientFrontendUtils::CreateTextButton

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 32 · function

```
TSharedRef<SButton> ConcertClientFrontendUtils::CreateTextButton(const FConcertActionDefinition & InDef)
```

AST · строки 32–57

```
34 Объявляет — const FButtonStyle* ButtonStyle = &FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ButtonStyleNames[(int32)InDef.Type]);
35 Вызывает check(ButtonStyle)
36 Объявляет — const float ButtonContentWidthPadding = 6.f;
37 Объявляет — const float PaddingCompensation = (ButtonStyle->NormalPadding.Left + ButtonStyle->NormalPadding.Right + ButtonContentWidthPadding * 2);
39 Возвращает SNew(SButton) .ButtonStyle(ButtonStyle) .ToolTipText(InDef.ToolTipText) .ContentPadding(FMargin(ButtonContentWidthPadding, 2.f)) .IsEnabled(InDef.IsEnabled) .Visibility_Lambda([IsVisible = InDef.IsVisible]() { return IsVisible.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Lambda([OnExecute = InDef.OnExecute]() { OnExecute.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SBox) .MinDesiredWidth(MinDesiredWidthForBtnAndIcon - PaddingCompensation) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle(ButtonIconSyle)) .Text(InDef.Text) .Justification(ETextJustify::Center) ] ]
```

<a id="sym-148972"></a>

## ConcertClientFrontendUtils::CreateTextButton::__anon384e1f1d0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 44 · function

```
ConcertClientFrontendUtils::CreateTextButton::__anon384e1f1d0102()
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [IsVisible = InDef.IsVisible]
44 Возвращает IsVisible.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-148973"></a>

## ConcertClientFrontendUtils::CreateTextButton::__anon384e1f1d0202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 45 · function

```
ConcertClientFrontendUtils::CreateTextButton::__anon384e1f1d0202()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [OnExecute = InDef.OnExecute]
45 Вызывает OnExecute.ExecuteIfBound()
45 Возвращает FReply::Handled()
```

<a id="sym-148974"></a>

## ConcertClientFrontendUtils::CreateIconButton

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 59 · function

```
TSharedRef<SButton> ConcertClientFrontendUtils::CreateIconButton(const FConcertActionDefinition & InDef)
```

AST · строки 59–75

```
61 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), ButtonStyleNames[(int32)InDef.Type]) .ToolTipText(InDef.ToolTipText) .ContentPadding(FMargin(0, 0)) .IsEnabled(InDef.IsEnabled) .Visibility_Lambda([IsVisible = InDef.IsVisible]() { return IsVisible.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Lambda([OnExecute = InDef.OnExecute]() { OnExecute.ExecuteIfBound(); return FReply::Handled(); }) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(TAttribute<const FSlateBrush*>::Create([IconStyleAttr = InDef.IconStyle]() { return FConcertFrontendStyle::Get()->GetBrush(IconStyleAttr.Get()); })) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-148975"></a>

## ConcertClientFrontendUtils::CreateIconButton::__anon384e1f1d0302

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 66 · function

```
ConcertClientFrontendUtils::CreateIconButton::__anon384e1f1d0302()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [IsVisible = InDef.IsVisible]
66 Возвращает IsVisible.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-148976"></a>

## ConcertClientFrontendUtils::CreateIconButton::__anon384e1f1d0402

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 67 · function

```
ConcertClientFrontendUtils::CreateIconButton::__anon384e1f1d0402()
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [OnExecute = InDef.OnExecute]
67 Вызывает OnExecute.ExecuteIfBound()
67 Возвращает FReply::Handled()
```

<a id="sym-148977"></a>

## ConcertClientFrontendUtils::CreateIconButton::__anon384e1f1d0502

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 72 · function

```
ConcertClientFrontendUtils::CreateIconButton::__anon384e1f1d0502()
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [IconStyleAttr = InDef.IconStyle]
72 Возвращает FConcertFrontendStyle::Get()->GetBrush(IconStyleAttr.Get())
```

<a id="sym-148978"></a>

## ConcertClientFrontendUtils::AppendButtons

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/ConcertClientFrontendUtils.h, строка 77 · function

```
void ConcertClientFrontendUtils::AppendButtons(TSharedRef<SHorizontalBox> InHorizBox,TArrayView<const FConcertActionDefinition> InDefs)
```

AST · строки 77–89

```
79 Перебор — for (const FConcertActionDefinition& Def : InDefs)
81   Операция — InHorizBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.0f)) [ Def.IconStyle.IsSet() ? CreateIconButton(Def) : CreateTextButton(Def) ]
```

<a id="sym-148979"></a>

## UE::ConcertClientSharedSlate::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetDelegates.h, строка 13 · prototype

```
UE::ConcertClientSharedSlate::DECLARE_DELEGATE_OneParam(FDragDropReplicatableObject,TConstArrayView<UObject * > DroppedObjects)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FDragDropReplicatableObject,TConstArrayView<UObject * > DroppedObjects). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-148980"></a>

## UE::ConcertClientSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetDelegates.h, строка 15 · prototype

```
UE::ConcertClientSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanDragDropObject,UObject & Object)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanDragDropObject,UObject & Object). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-148981"></a>

## UE::ConcertClientSharedSlate::CreateObjectHierarchyForComponentHierarchy

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetFactories.h, строка 29 · prototype

```
TSharedRef<ConcertSharedSlate::IObjectHierarchyModel> UE::ConcertClientSharedSlate::CreateObjectHierarchyForComponentHierarchy()
```

[Разбор связанной реализации](symbols-0149.md#sym-148835)

Комментарий исходника

```
Builds a similar tree hierarchy as SSubobjectEditor. Reports only components as subobjects.
```

<a id="sym-148982"></a>

## UE::ConcertClientSharedSlate::CreateEditorObjectNameModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetFactories.h, строка 32 · prototype

```
TSharedRef<ConcertSharedSlate::IObjectNameModel> UE::ConcertClientSharedSlate::CreateEditorObjectNameModel()
```

[Разбор связанной реализации](symbols-0149.md#sym-148836)

Комментарий исходника

```
Name model that uses editor data for determining display names: actors use their labels, components ask USubobjectDataSubsystem.
```

<a id="sym-148983"></a>

## UE::ConcertClientSharedSlate::CreateTransactionalStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetFactories.h, строка 40 · prototype

```
TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> UE::ConcertClientSharedSlate::CreateTransactionalStreamModel(const TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> & BaseModel,UObject & OwnerObject)
```

[Разбор связанной реализации](symbols-0149.md#sym-148837)

Комментарий исходника

```
Wraps the passed in BaseModel and makes it transactional.
All calls that modify the underlying model was wrapped with scoped transactions.

@param OwnerObject The object containing the FConcertObjectReplicationMap - used for transactions.
```

<a id="sym-148984"></a>

## UE::ConcertClientSharedSlate::CreateTransactionalStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetFactories.h, строка 45 · prototype

```
TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> UE::ConcertClientSharedSlate::CreateTransactionalStreamModel()
```

[Разбор связанной реализации](symbols-0149.md#sym-148838)

Комментарий исходника

```
Simpler CreateTransactionalStreamModel overload that internally creates an UObject and sets it up automatically.
```

<a id="sym-148985"></a>

## UE::ConcertClientSharedSlate::CreateFilterablePropertyTreeView

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetFactories.h, строка 77 · prototype

```
TSharedRef<ConcertSharedSlate::IPropertyTreeView> UE::ConcertClientSharedSlate::CreateFilterablePropertyTreeView(FFilterablePropertyTreeViewParams Params)
```

[Разбор связанной реализации](symbols-0149.md#sym-148840)

Комментарий исходника

```
Creates a tree view that allows filtering of properties based on their type.

There is a combo box to the left of the search bar for managing the used filters.
The user can toggle used filters on and off under the search bar.
```

<a id="sym-148986"></a>

## UE::ConcertClientSharedSlate::CreateDropTargetOutlinerWrapper

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ClientReplicationWidgetFactories.h, строка 88 · prototype

```
ConcertSharedSlate::FWrapOutlinerWidget UE::ConcertClientSharedSlate::CreateDropTargetOutlinerWrapper(FCreateDropTargetOutlinerWrapperParams Params)
```

[Разбор связанной реализации](symbols-0149.md#sym-148841)

Комментарий исходника

```
Returns a delegate that wraps the replication outliner with a SDropTarget: it allows users to drag-drop actors.
```

<a id="sym-148987"></a>

## UE::ConcertClientSharedSlate::FStreamExtenderBySettings::FStreamExtenderBySettings

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/Extension/StreamExtenderBySettings.h, строка 18 · prototype

```
UE::ConcertClientSharedSlate::FStreamExtenderBySettings::FStreamExtenderBySettings(TAttribute<const FConcertStreamObjectAutoBindingRules * > InReplicationSettingsAttribute)
```

[Разбор связанной реализации](symbols-0149.md#sym-148843)

<a id="sym-148988"></a>

## UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/Extension/StreamExtenderBySettings.h, строка 21 · prototype

```
void UE::ConcertClientSharedSlate::FStreamExtenderBySettings::ExtendStream(UObject & ExtendedObject,ConcertSharedSlate::IStreamExtensionContext & Context)
```

[Разбор связанной реализации](symbols-0149.md#sym-148844)

Комментарий исходника

```
~ Begin IStreamExtender Interface
```

<a id="sym-148989"></a>

## UE::ConcertClientSharedSlate::FActorSelectionSourceModel::FActorSelectionSourceModel

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/ActorSelectionSourceModel.h, строка 14 · prototype

```
UE::ConcertClientSharedSlate::FActorSelectionSourceModel::FActorSelectionSourceModel()
```

[Разбор связанной реализации](symbols-0149.md#sym-148856)

<a id="sym-148990"></a>

## UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetRootSources

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/ActorSelectionSourceModel.h, строка 17 · prototype

```
TArray<ConcertSharedSlate::FObjectSourceCategory> UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetRootSources() const
```

[Разбор связанной реализации](symbols-0149.md#sym-148857)

Комментарий исходника

```
~ Begin IObjectSelectionSourceModel Interface
```

<a id="sym-148991"></a>

## UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetContextMenuOptions

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/ActorSelectionSourceModel.h, строка 18 · prototype

```
TArray<TSharedRef<ConcertSharedSlate::IObjectSourceModel>> UE::ConcertClientSharedSlate::FActorSelectionSourceModel::GetContextMenuOptions(const FSoftObjectPath & Item)
```

[Разбор связанной реализации](symbols-0149.md#sym-148858)

<a id="sym-148992"></a>

## UE::ConcertClientSharedSlate::FSelectedActorsSource::GetDisplayInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/SelectedActorsSource.h, строка 15 · prototype

```
ConcertSharedSlate::FSourceDisplayInfo UE::ConcertClientSharedSlate::FSelectedActorsSource::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0149.md#sym-148859)

Комментарий исходника

```
~ Begin IObjectSourceModel Interface
```

<a id="sym-148993"></a>

## UE::ConcertClientSharedSlate::FSelectedActorsSource::GetNumSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/SelectedActorsSource.h, строка 16 · prototype

```
uint32 UE::ConcertClientSharedSlate::FSelectedActorsSource::GetNumSelectableItems() const
```

[Разбор связанной реализации](symbols-0149.md#sym-148860)

<a id="sym-148994"></a>

## UE::ConcertClientSharedSlate::FSelectedActorsSource::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/SelectedActorsSource.h, строка 17 · prototype

```
void UE::ConcertClientSharedSlate::FSelectedActorsSource::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FSelectableObjectInfo & SelectableOption)> Delegate) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148861)

<a id="sym-148995"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::GetDisplayInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/WorldActorSource.h, строка 16 · prototype

```
ConcertSharedSlate::FSourceDisplayInfo UE::ConcertClientSharedSlate::FWorldActorSource::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0149.md#sym-148862)

Комментарий исходника

```
~ Begin IObjectSourceModel Interface
```

<a id="sym-148996"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/WorldActorSource.h, строка 17 · prototype

```
uint32 UE::ConcertClientSharedSlate::FWorldActorSource::GetNumSelectableItems() const
```

[Разбор связанной реализации](symbols-0149.md#sym-148863)

<a id="sym-148997"></a>

## UE::ConcertClientSharedSlate::FWorldActorSource::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/ObjectSource/WorldActorSource.h, строка 18 · prototype

```
void UE::ConcertClientSharedSlate::FWorldActorSource::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FSelectableObjectInfo & SelectableOption)> Delegate) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148866)

<a id="sym-148998"></a>

## UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetClass

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.h, строка 24 · prototype

```
void UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetClass(UClass * InClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-148999"></a>

## UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetDisplayInfo

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.h, строка 27 · prototype

```
ConcertSharedSlate::FSourceDisplayInfo UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetDisplayInfo() const
```

Комментарий исходника

```
~ Begin IPropertySourceModel Interface
```

<a id="sym-149000"></a>

## UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.h, строка 28 · function

```
uint32 UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetNumSelectableItems() const
```

AST · строки 28–28

```
28 Возвращает NumProperties
```

