# Записи 2108001–2109000

[По модулям](README.md) · [Предыдущий том](symbols-2108.md) · [Следующий том](symbols-2110.md)

<a id="sym-2108001"></a>

## train_policy

Plugins/Experimental/LearningCore/Content/Python/learning_core/ppo.py, строка 202 · function

```
train_policy(self, mask, obs, act, mod, mem, adv, logp, policy_window)
```

AST · строки 202–270

```
206 Вызывает self.optim_policy.zero_grad()
210 Записывает в loss_surr значение 0.0
211 Записывает в loss_ent значение 0.0
212 Записывает в loss_reg значение 0.0
214 Записывает в policy_mem значение mem[:,0]
216 Цикл — for i in range(0, policy_window)
218   Записывает в act_enc_policy_mem значение self.policy(torch.cat([self.encoder(obs[:,i]), policy_mem], dim=-1))
219   Записывает в act_enc, policy_mem значение act_enc_policy_mem[:,:self.act_enc_num], act_enc_policy_mem[:,self.act_enc_num:]
220   Записывает в act_dist значение self.decoder(act_enc)
235   Записывает в ratio значение schema_log_prob(self.action_schema, act_dist, act[:,i], mod[:,i]) - logp[:,i]
237   Записывает в surr значение torch.min(ratio, ratio.clamp(self.eps_clip_log_min, self.eps_clip_log_max))
239   Обновляет loss_surr операцией += с self.action_surr_weight * (mask[:,i] * adv[:,i] * -(surr / self.act_num)).mean() / policy_window
240   Обновляет loss_ent операцией += с self.action_ent_weight * (mask[:,i] * -(schema_entropy(self.action_schema, act_dist, mod[:,i]) / self.act_num)).mean() / policy_window
241   Обновляет loss_reg операцией += с self.action_reg_weight * (mask[:,i] * (schema_regularization(self.action_schema, act_dist) / self.act_num)).mean() / policy_window
243 Записывает в loss_policy значение loss_surr + loss_ent + loss_reg
247 Вызывает loss_policy.backward()
249 Если self.use_grad_norm_max_clipping
250   Вызывает nn.utils.clip_grad_norm_(self.policy.parameters(), max_norm=self.grad_norm_max)
251   Вызывает nn.utils.clip_grad_norm_(self.encoder.parameters(), max_norm=self.grad_norm_max)
252   Вызывает nn.utils.clip_grad_norm_(self.decoder.parameters(), max_norm=self.grad_norm_max)
254 Вызывает self.optim_policy.step()
258 В контексте — with torch.no_grad()
259   Записывает в encoder_grad_norm значение torch.zeros([1]) if list(self.encoder.parameters()) == [] else torch.norm(torch.stack([torch.norm(p.grad) for p in self.encoder.parameters() if p.grad is not None]))
260   Записывает в decoder_grad_norm значение torch.zeros([1]) if list(self.decoder.parameters()) == [] else torch.norm(torch.stack([torch.norm(p.grad) for p in self.decoder.parameters() if p.grad is not None]))
261   Записывает в policy_grad_norm значение torch.norm(torch.stack([torch.norm(p.grad) for p in self.policy.parameters() if p.grad is not None]))
263 Возвращает ( encoder_grad_norm.item(), decoder_grad_norm.item(), policy_grad_norm.item(), loss_surr.item(), loss_ent.item(), loss_reg.item(), loss_policy.item())
```

<a id="sym-2108002"></a>

## extract_from_buffer

Plugins/Experimental/LearningCore/Content/Python/learning_core/ppo.py, строка 273 · function

```
extract_from_buffer(self, buffer)
```

AST · строки 273–288

```
275 Записывает в obs значение torch.as_tensor(buffer['obs'], device=self.policy.device)
276 Записывает в obs_next значение torch.as_tensor(buffer['obs_next'], device=self.policy.device)
277 Записывает в act значение torch.as_tensor(buffer['act'], device=self.policy.device)
278 Записывает в mod значение torch.as_tensor(buffer['mod'], device=self.policy.device)
279 Записывает в mem значение torch.as_tensor(buffer['mem'], device=self.policy.device)
280 Записывает в mem_next значение torch.as_tensor(buffer['mem_next'], device=self.policy.device)
281 Записывает в rew значение buffer['rew']
282 Записывает в terminated значение buffer['terminated']
283 Записывает в truncated значение buffer['truncated']
285 Если np.all(rew == 0.0)
285   Вызывает logger.warning('All rewards were zero!')
286 Если np.all(terminated | truncated)
286   Вызывает logger.warning('All episodes were zero length!')
288 Возвращает (obs, obs_next, act, mod, mem, mem_next, rew, terminated, truncated)
```

<a id="sym-2108003"></a>

## warmup_critic

Plugins/Experimental/LearningCore/Content/Python/learning_core/ppo.py, строка 291 · function

```
warmup_critic( self, buffer, critic_batch_size, recompute_returns_iterations=10, train_iterations=25, update_func=None)
```

AST · строки 291–355

```
299 Записывает в (obs, obs_next, act, mod, mem, mem_next, rew, terminated, truncated) значение self.extract_from_buffer(buffer)
309 Записывает в grads_encoder значение []
310 Записывает в grads_critic значение []
311 Записывает в critic_ret_losses значение []
312 Записывает в critic_reg_losses значение []
313 Записывает в critic_losses значение []
315 Цикл — for _ in range(recompute_returns_iterations): # Recompute Returns
319   Записывает в _, returns, _ значение self.compute_advantages_and_returns( obs, obs_next, mem, mem_next, rew, terminated, truncated, warn_about_advantages=False)
331   Цикл — for _ in range(train_iterations)
333     Записывает в indices значение torch.randint(0, len(obs), size=[critic_batch_size])
335     Записывает в grad_encoder, grad_critic, loss_ret, loss_reg, loss_critic значение self.train_critic( obs[indices], mem[indices], returns[indices])
340     Вызывает grads_encoder.append(grad_encoder)
341     Вызывает grads_critic.append(grad_critic)
342     Вызывает critic_ret_losses.append(loss_ret)
343     Вызывает critic_reg_losses.append(loss_reg)
344     Вызывает critic_losses.append(loss_critic)
346     Если update_func is not None
347       Вызывает update_func()
349 Возвращает { "grads/encoder": grads_encoder, "grads/critic": grads_critic, "loss/critic_ret": critic_ret_losses, "loss/critic_reg": critic_reg_losses, "loss/critic": critic_losses, }
```

<a id="sym-2108004"></a>

## train

Plugins/Experimental/LearningCore/Content/Python/learning_core/ppo.py, строка 358 · function

```
train( self, buffer, policy_batch_size, critic_batch_size, iterations, policy_window, update_func=None)
```

AST · строки 358–496

```
367 В контексте — with Profile('PPO load tensors')
369   Записывает в (obs, obs_next, act, mod, mem, mem_next, rew, terminated, truncated) значение self.extract_from_buffer(buffer)
379 В контексте — with Profile('PPO gae')
381   Записывает в adv, returns, returns_mean значение self.compute_advantages_and_returns( obs, obs_next, mem, mem_next, rew, terminated, truncated)
387 В контексте — with Profile('PPO log prob')
389   Записывает в logp значение self.compute_old_logp(obs, mem, act, mod)
391 В контексте — with Profile('PPO create batches')
393   Операция — assert policy_window >= 1
400   Записывает в window_indices значение []
401   Записывает в window_masks значение []
403   Цикл — for i in range(len(obs) - policy_window)
405     Вызывает window_indices.append(i + np.arange(policy_window))
407     Записывает в done_indices значение (terminated | truncated)[i:i+policy_window].nonzero()[0]
409     Если len(done_indices) > 0
410       Вызывает window_masks.append(np.arange(policy_window) <= done_indices.min())
411     Иначе
412       Вызывает window_masks.append(np.ones([policy_window], dtype=bool))
414   Записывает в window_indices значение np.array(window_indices)
415   Записывает в window_masks значение np.array(window_masks)
417   Записывает в window_indices значение torch.as_tensor(window_indices, device=self.critic.device, dtype=torch.long)
418   Записывает в window_masks значение torch.as_tensor(window_masks, device=self.critic.device, dtype=torch.bool)
421 В контексте — with Profile('PPO train')
423   Записывает в grads_encoder значение []
424   Записывает в grads_decoder значение []
425   Записывает в grads_policy значение []
426   Записывает в grads_critic значение []
428   Записывает в critic_ret_losses значение []
429   Записывает в critic_reg_losses значение []
430   Записывает в critic_losses значение []
432   Записывает в policy_surr_losses значение []
433   Записывает в policy_ent_losses значение []
434   Записывает в policy_reg_losses значение []
435   Записывает в policy_losses значение []
437   Цикл — for _ in range(iterations): # Train Critic
441     Записывает в critic_batch_indices значение torch.randint(0, len(obs), size=[critic_batch_size])
443     Записывает в critic_grad_encoder, grad_critic, loss_ret, loss_reg, loss_critic значение self.train_critic( obs[critic_batch_indices], mem[critic_batch_indices], returns[critic_batch_indices])
448     Вызывает critic_ret_losses.append(loss_ret)
449     Вызывает critic_reg_losses.append(loss_reg)
450     Вызывает critic_losses.append(loss_critic)
454     Записывает в policy_batch значение torch.randint(0, len(window_indices), size=[policy_batch_size])
455     Записывает в policy_batch_indices значение window_indices[policy_batch]
456     Записывает в policy_batch_masks значение window_masks[policy_batch]
458     Записывает в policy_grad_encoder, grad_decoder, grad_policy, loss_surr, loss_ent, loss_reg, loss_policy значение self.train_policy( policy_batch_masks, obs[policy_batch_indices], act[policy_batch_indices], mod[policy_batch_indices], mem[policy_batch_indices], adv[policy_batch_indices], logp[policy_batch_indices], policy_window)
468     Вызывает policy_surr_losses.append(loss_surr)
469     Вызывает policy_ent_losses.append(loss_ent)
470     Вызывает policy_reg_losses.append(loss_reg)
471     Вызывает policy_losses.append(loss_policy)
475     Вызывает grads_encoder.append((critic_grad_encoder + policy_grad_encoder) / 2)
476     Вызывает grads_decoder.append(grad_decoder)
477     Вызывает grads_policy.append(grad_policy)
478     Вызывает grads_critic.append(grad_critic)
480     Если update_func is not None
481       Вызывает update_func()
483 Возвращает { "grads/encoder": grads_encoder, "grads/decoder": grads_decoder, "grads/policy": grads_policy, "grads/critic": grads_critic, "loss/critic_ret": critic_ret_losses, "loss/critic_reg": critic_reg_losses, "loss/critic": critic_losses, "loss/policy_surr": policy_surr_losses, "loss/policy_ent": policy_ent_losses, "loss/policy_reg": policy_reg_losses, "loss/policy": policy_losses, "experience/avg_return": returns_mean, }
```

<a id="sym-2108005"></a>

## train

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_behavior_cloning.py, строка 22 · function

```
train(config, communicator:AbstractCommunicator, trackers: list[AbstractExperimentTracker] = [])
```

AST · строки 22–299

```
24 Записывает в task_directory значение config['TaskDirectory']
27 Записывает в observation_schema значение config['Schemas']['Observations'][0]['Schema']
28 Записывает в action_schema значение config['Schemas']['Actions'][0]['Schema']
29 Записывает в act_enc_num значение action_schema['EncodedSize']
30 Записывает в act_num значение schema_act_num(action_schema)
31 Записывает в act_mod_num значение action_schema['ModifierSize']
33 Записывает в memory_state_num значение int(config['PolicySettings']['MemoryStateSize'])
35 Записывает в embed_normalization значение config['EmbedNormalizationsInWeights']
37 Записывает в bc_config значение config['BehaviorCloningSettings']
38 Записывает в niterations значение int(bc_config['IterationNum'])
39 Записывает в lr значение bc_config['LearningRate']
40 Записывает в lr_gamma значение bc_config['LearningRateDecay']
41 Записывает в lr_step_size значение bc_config['LearningRateDecayStepSize']
42 Записывает в weight_decay значение bc_config['WeightDecay']
43 Записывает в batch_size значение int(bc_config['BatchSize'])
44 Записывает в window значение int(bc_config['Window'])
45 Записывает в action_dist_weight значение 1.0
46 Записывает в action_reg_weight значение bc_config['ActionRegularizationWeight']
47 Записывает в action_ent_weight значение bc_config['ActionEntropyWeight']
48 Записывает в observation_noise_scale значение bc_config['ObservationNoiseScale']
50 Записывает в seed значение int(bc_config['Seed'])
52 Если config['Device'] == 'GPU'
53   Если torch.cuda.is_available()
54     Записывает в device значение 'cuda'
55   Иначе
56     Вызывает logger.warning('GPU does not support CUDA. Defaulting to CPU training.')
57     Записывает в device значение 'cpu'
58 Иначе, если config['Device'] == 'CPU'
59   Записывает в device значение 'cpu'
60 Иначе
61   Вызывает logger.warning('Unknown training device "%s". Defaulting to CPU training.' % bc_config['Device'])
62   Записывает в device значение 'cpu'
64 Записывает в save_snapshots значение bc_config['SaveSnapshots']
65 Записывает в iterations_per_snapshot значение bc_config['IterationsPerSnapshot']
66 Записывает в iterations_per_sync значение 10
68 Вызывает logger.info(json.dumps(config, indent=4))
70 Вызывает np.random.seed(seed)
71 Вызывает torch.manual_seed(seed)
72 Вызывает torch.set_num_threads(1)
75 Записывает в policy_network_id значение 0
76 Вызывает logger.info('Receiving Policy...')
77 Записывает в policy_network значение communicator.get_network(policy_network_id)
80 Записывает в encoder_network_id значение 1
81 Вызывает logger.info('Receiving Encoder...')
82 Записывает в encoder_network значение communicator.get_network(encoder_network_id)
85 Записывает в decoder_network_id значение 2
86 Вызывает logger.info('Receiving Decoder...')
87 Записывает в decoder_network значение communicator.get_network(decoder_network_id)
90 Записывает в replay_buffer_id значение 0
91 В контексте — with Profile('Waiting for Experience...')
92   Записывает в response, buffer, _ значение communicator.receive_experience(replay_buffer_id)
96 Вызывает logger.info('Creating Optimizer...')
98 Записывает в optimizer_policy значение torch.optim.AdamW( list(policy_network.parameters()) + list(encoder_network.parameters()) + list(decoder_network.parameters()), lr=lr, amsgrad=True, weight_decay=weight_decay)
106 Записывает в scheduler_policy значение torch.optim.lr_scheduler.ExponentialLR(optimizer_policy, gamma=lr_gamma)
108 Вызывает logger.info('Processing data...')
110 Записывает в observations значение buffer['obs']
111 Записывает в actions значение buffer['act']
113 Вызывает schema_annotate_normalization_observation(observation_schema, observations)
114 Вызывает schema_annotate_normalization_action(action_schema, actions)
116 Если embed_normalization
117   Вызывает schema_write_norm_to_network(observation_schema, encoder_network.model)
118   Вызывает freeze_denorm_layers(decoder_network.model)
120 Если not embed_normalization
121   Записывает в observations значение schema_normalize_observation(observation_schema, observations)
122 Записывает в actions значение schema_normalize_action(action_schema, actions)
124 Цикл — for tracker in trackers
125   Вызывает tracker.initialize_tracker()
126   Вызывает tracker.track_dict(config, "config.json")
128 Записывает в episode_starts значение buffer['starts']
129 Записывает в episode_lengths значение buffer['lengths']
130 Записывает в episode_ends значение torch.as_tensor(episode_lengths + episode_starts, device=device)
131 Записывает в episode_starts значение torch.as_tensor(episode_starts, device=device)
135 Вызывает logger.info('Begin Training...')
137 Записывает в rolling_avg_loss значение None
138 Записывает в ti значение 0
140 Цикл с условием — while ti <= niterations: # Check if we need to stop
144   Если communicator.has_stop()
145     Записывает в response значение communicator.receive_stop()
146     Операция — assert response == UE_RESPONSE_SUCCESS
147     Выходит из ближайшего цикла или switch — break
151   Цикл — for _ in range(iterations_per_sync): # Check for completion
155     Если ti > niterations
156       Записывает в response значение communicator.send_complete()
157       Операция — assert response == UE_RESPONSE_SUCCESS
158       Выходит из ближайшего цикла или switch — break
162     В контексте — with Profile('Training')
164       Записывает в observations значение torch.as_tensor(observations, dtype=torch.float32, device=device)
165       Записывает в actions значение torch.as_tensor(actions, dtype=torch.float32, device=device)
167       Вызывает optimizer_policy.zero_grad()
170       Записывает в max_steps значение len(observations)
171       Записывает в batch_starts значение torch.randint(0, max_steps - window + 1, size=[batch_size], device=device)
172       Записывает в selected_episode_ids значение torch.searchsorted(episode_starts, batch_starts, right=True) - 1
174       Записывает в batch_indices значение batch_starts.unsqueeze(1) + torch.arange(window, device=device)
175       Записывает в batch_masks значение batch_indices < episode_ends.index_select(0, selected_episode_ids).unsqueeze(1)
177       Записывает в batch_obs значение observations[batch_indices]
178       Записывает в batch_act значение actions[batch_indices]
181       Записывает в batch_obs_noise_mask значение schema_noise_mask_observation(observation_schema, batch_obs.reshape(-1, batch_obs.shape[-1])).view_as(batch_obs)
182       Записывает в batch_obs_noise значение batch_obs_noise_mask * torch.randn_like(batch_obs) * torch.rand(batch_size, device=device)[:,None,None] * observation_noise_scale
186       Записывает в loss_dist значение 0.0
187       Записывает в loss_ent значение 0.0
188       Записывает в loss_reg значение 0.0
190       Записывает в policy_mem значение torch.zeros([batch_size, memory_state_num], dtype=torch.float, device=device)
192       Цикл — for i in range(window)
194         Записывает в act_enc_policy_mem значение policy_network(torch.cat([encoder_network(batch_obs[:,i] + batch_obs_noise[:,i]), policy_mem], dim=-1))
195         Записывает в act_enc, policy_mem значение act_enc_policy_mem[:,:act_enc_num], act_enc_policy_mem[:,act_enc_num:]
196         Записывает в act_dist значение decoder_network(act_enc)
197         Записывает в act_mod значение torch.zeros([batch_size, act_mod_num], device=device, dtype=torch.float32)
199         Записывает в valid_count значение batch_masks[:, i].float().sum().clamp_min(1.0)
201         Обновляет loss_dist операцией += с action_dist_weight * ((batch_masks[:,i] * -(schema_log_prob(action_schema, act_dist, batch_act[:,i], act_mod) / act_num)).sum() / valid_count) / window
202         Обновляет loss_ent операцией += с action_ent_weight * ((batch_masks[:,i] * -(schema_entropy(action_schema, act_dist, act_mod) / act_num)).sum() / valid_count) / window
203         Обновляет loss_reg операцией += с action_reg_weight * ((batch_masks[:,i] * (schema_regularization(action_schema, act_dist) / act_num)).sum() / valid_count) / window
205       Записывает в loss значение loss_dist + loss_ent + loss_reg
209       Вызывает loss.backward()
210       Вызывает optimizer_policy.step()
212     Вызывает communicator.send_ping()
216     В контексте — with Profile('Logging')
218       Если rolling_avg_loss is None
219         Записывает в rolling_avg_loss значение loss.item()
220       Иначе
221         Записывает в rolling_avg_loss значение rolling_avg_loss * 0.99 + loss.item() * 0.01
223       Вызывает logger.info('\rIter: %7i Loss: %7.5f' % (ti, rolling_avg_loss))
224       Вызывает sys.stdout.flush()
226       Цикл — for tracker in trackers
227         Записывает в tracked_stats значение [ ('loss/loss', loss.item(), ti), ('loss/dist', loss_dist.item(), ti), ('loss/ent', loss_ent.item(), ti), ('loss/reg', loss_reg.item(), ti) ]
233         Вызывает tracker.track(tracked_stats)
237     Если save_snapshots and ti % iterations_per_snapshot == 0
239       Записывает в snapshot_path значение os.path.join(task_directory, "Snapshots")
240       Если not os.path.exists(snapshot_path)
241         Вызывает os.makedirs(snapshot_path)
243       Записывает в policy_snapshot значение os.path.join(snapshot_path, 'policy' + '.bin')
244       Вызывает save_snapshot_to_file(policy_network, policy_snapshot)
245       Вызывает logger.info('Saved Policy Snapshot to: "%s"' % policy_snapshot)
247       Записывает в encoder_snapshot значение os.path.join(snapshot_path, 'encoder' + '.bin')
248       Вызывает save_snapshot_to_file(encoder_network, encoder_snapshot)
249       Вызывает logger.info('Saved Encoder Snapshot to: "%s"' % encoder_snapshot)
252       Если embed_normalization
253         Записывает в original_decoder_state значение copy.deepcopy(decoder_network.model.state_dict())
254         Вызывает schema_write_denorm_to_network(action_schema, decoder_network.model, DecoderType.DISTRIBUTION)
256       Записывает в decoder_snapshot значение os.path.join(snapshot_path, 'decoder' + '.bin')
257       Вызывает save_snapshot_to_file(decoder_network, decoder_snapshot)
258       Вызывает logger.info('Saved Decoder Snapshot to: "%s"' % decoder_snapshot)
260       Если embed_normalization
262         Вызывает decoder_network.model.load_state_dict(original_decoder_state)
264       Цикл — for tracker in trackers
265         Записывает в snapshots значение [policy_snapshot, encoder_snapshot, decoder_snapshot]
266         Вызывает tracker.track_snapshots(snapshots, str(ti))
268     Обновляет ti операцией += с 1
272     Если ti % lr_step_size == 0
273       Вызывает scheduler_policy.step()
275   Записывает в networks_version значение ti
279   В контексте — with Profile('Pushing Policy...')
280     Записывает в response значение communicator.send_network(0, policy_network, networks_version)
281     Операция — assert response == UE_RESPONSE_SUCCESS
283   В контексте — with Profile('Pushing Encoder...')
284     Записывает в response значение communicator.send_network(1, encoder_network, networks_version)
285     Операция — assert response == UE_RESPONSE_SUCCESS
287   В контексте — with Profile('Pushing Decoder...')
288     Если embed_normalization
289       Записывает в original_decoder_state значение copy.deepcopy(decoder_network.model.state_dict())
290       Вызывает schema_write_denorm_to_network(action_schema, decoder_network.model, DecoderType.DISTRIBUTION)
291     Записывает в response значение communicator.send_network(2, decoder_network, networks_version)
292     Операция — assert response == UE_RESPONSE_SUCCESS
293     Если embed_normalization
294       Вызывает decoder_network.model.load_state_dict(original_decoder_state)
296 Цикл — for tracker in trackers
297   Вызывает tracker.close()
299 Вызывает logger.info("Done!")
```

<a id="sym-2108006"></a>

## check_array

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 28 · function

```
check_array(check_name, arr)
```

AST · строки 28–53

```
29 Операция — """ Checks an array for nans/infs """
31 Если not UE_LEARNING_DEVELOPMENT
31   Завершает вызов без значения
33 В контексте — with torch.no_grad()
34   Записывает в arr_numpy значение arr.detach().cpu().numpy()
36   Если np.any(~np.isfinite(arr_numpy))
38     Вызывает logger.info("%s %f %f %f %f %i %i %i %i %i %s" % ( check_name, arr_numpy.min(), arr_numpy.max(), arr_numpy.mean(), arr_numpy.std(), np.any(~np.isfinite(arr_numpy)), np.any(np.isinf(arr_numpy)), np.any(np.isposinf(arr_numpy)), np.any(np.isneginf(arr_numpy)), np.any(np.isnan(arr_numpy)), str(arr_numpy)))
51     Вызывает logging.shutdown()
53     Выбрасывает исключение — raise Exception()
```

<a id="sym-2108007"></a>

## check_network

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 55 · function

```
check_network(check_name, network)
```

AST · строки 55–60

```
56 Операция — """ Checks a network for nans/infs """
58 В контексте — with torch.no_grad()
59   Цикл — for name, param in network.named_parameters()
60     Вызывает check_array(check_name + '_' + name, param)
```

<a id="sym-2108008"></a>

## check_network_gradients

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 62 · function

```
check_network_gradients(check_name, network)
```

AST · строки 62–68

```
63 Операция — """ Checks a network's gradients for nans/infs """
65 В контексте — with torch.no_grad()
66   Цикл — for name, param in network.named_parameters()
67     Если param.grad is not None
68       Вызывает check_array(check_name + '_' + name + '_grad', param.grad)
```

<a id="sym-2108009"></a>

## check_scalar

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 70 · function

```
check_scalar(check_name, value)
```

AST · строки 70–76

```
71 Операция — """ Checks a scalar for nans/infs """
73 В контексте — with torch.no_grad()
74   Записывает в value_item значение value.item()
75   Если not np.isfinite(value_item)
76     Вызывает logger.info(check_name, value_item)
```

<a id="sym-2108010"></a>

## __init__

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 82 · function

```
__init__(self, name)
```

AST · строки 82–84

```
83 Записывает в self.name значение name
84 Записывает в self.enabled значение logger.isEnabledFor(logging.INFO) and UE_LEARNING_PROFILE
```

<a id="sym-2108011"></a>

## __enter__

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 86 · function

```
__enter__(self)
```

AST · строки 86–88

```
87 Если self.enabled
88   Записывает в self.start_time значение time.time()
```

<a id="sym-2108012"></a>

## __exit__

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 90 · function

```
__exit__(self, type, value, traceback)
```

AST · строки 90–100

```
91 Если self.enabled
92   Записывает в gib_conversion значение 1024 ** 3
93   Записывает в allocated значение torch.cuda.memory_allocated() / gib_conversion
94   Записывает в reserved значение torch.cuda.memory_reserved() / gib_conversion
95   Записывает в elapsed_ms значение round((time.time() - self.start_time) * 1000)
96   Записывает в message значение ( f"Profile| {self.name:<25s} {elapsed_ms:6d}ms   " f"GPU Usage| Allocated: {allocated:.2f} GiB, Reserved: {reserved:.2f} GiB" )
100   Вызывает logger.info(message)
```

<a id="sym-2108013"></a>

## load_snapshot

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 113 · function

```
load_snapshot(data, network)
```

AST · строки 113–128

```
115 Записывает в magic значение struct.unpack("I", data[0:4].tobytes())[0]
116 Операция — assert magic == UE_LEARNING_NEURAL_NETWORK_MAGIC_NUMBER
117 Записывает в version значение struct.unpack("I", data[4:8].tobytes())[0]
118 Операция — assert version == UE_LEARNING_NEURAL_NETWORK_VERSION_NUMBER
119 Записывает в input_num значение struct.unpack("I", data[8:12].tobytes())[0]
120 Записывает в output_num значение struct.unpack("I", data[12:16].tobytes())[0]
121 Записывает в compatibility_hash значение struct.unpack("I", data[16:20].tobytes())[0]
122 Записывает в network_filedata_size значение struct.unpack("I", data[20:24].tobytes())[0]
125 Вызывает network.load_from_filedata(data[24:])
126 Записывает в network.input_num значение input_num
127 Записывает в network.output_num значение output_num
128 Записывает в network.compatibility_hash значение compatibility_hash
```

<a id="sym-2108014"></a>

## save_snapshot

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 130 · function

```
save_snapshot(data, network)
```

AST · строки 130–137

```
131 Записывает в data[ 0: 4] значение np.frombuffer(struct.pack("I", UE_LEARNING_NEURAL_NETWORK_MAGIC_NUMBER), np.uint8)
132 Записывает в data[ 4: 8] значение np.frombuffer(struct.pack("I", UE_LEARNING_NEURAL_NETWORK_VERSION_NUMBER), np.uint8)
133 Записывает в data[ 8:12] значение np.frombuffer(struct.pack("I", network.input_num), np.uint8)
134 Записывает в data[12:16] значение np.frombuffer(struct.pack("I", network.output_num), np.uint8)
135 Записывает в data[16:20] значение np.frombuffer(struct.pack("I", network.compatibility_hash), np.uint8)
136 Записывает в data[20:24] значение np.frombuffer(struct.pack("I", network.get_filedata_size()), np.uint8)
137 Вызывает network.save_to_filedata(data[24:])
```

<a id="sym-2108015"></a>

## get_snapshot_byte_num

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 139 · function

```
get_snapshot_byte_num(network)
```

AST · строки 139–140

```
140 Возвращает (4 + 4 + 4 + 4 + 4 + 4 + network.get_filedata_size())
```

<a id="sym-2108016"></a>

## save_snapshot_to_file

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 142 · function

```
save_snapshot_to_file(network, filename)
```

AST · строки 142–146

```
143 В контексте — with open(filename, 'wb') as f
144   Записывает в data значение np.zeros([get_snapshot_byte_num(network)], dtype=np.uint8)
145   Вызывает save_snapshot(data, network)
146   Вызывает f.write(data.tobytes())
```

<a id="sym-2108017"></a>

## load_snapshot_from_file

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 148 · function

```
load_snapshot_from_file(network, filename)
```

AST · строки 148–151

```
149 В контексте — with open(filename, 'rb') as f
150   Записывает в data значение np.frombuffer(f.read(), dtype=np.uint8)
151   Вызывает load_snapshot(data, network)
```

<a id="sym-2108018"></a>

## create_task_dir

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 169 · function

```
create_task_dir(base_dir, task_name, task_id_override=None)
```

AST · строки 169–197

```
174 Записывает в task_name значение task_name.strip("/").strip("\\")
176 Если task_id_override
177   Записывает в candidate_path значение os.path.join(base_dir, f"{task_name}{task_id_override}")
178   Если not os.path.exists(candidate_path)
179     Вызывает os.makedirs(candidate_path)
180     Возвращает (candidate_path, task_id_override)
181   Иначе, если not os.listdir(candidate_path)
183     Возвращает (candidate_path, task_id_override)
184   Иначе
186     Выбрасывает исключение — raise Exception(f"Can't make dir with {candidate_path} because it already exists and is not empty.")
187 Иначе
189   Записывает в task_id значение 0
190   Цикл с условием — while True
191     Записывает в candidate_path значение os.path.join(base_dir, f"{task_name}{task_id}")
193     Если not os.path.exists(candidate_path)
194       Вызывает os.makedirs(candidate_path)
195       Возвращает (candidate_path, task_id)
197     Обновляет task_id операцией += с 1
```

<a id="sym-2108019"></a>

## _mask_to_indices_exclusive

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 202 · function

```
_mask_to_indices_exclusive(m, device)
```

AST · строки 202–206

```
203 Записывает в indices значение [[] for i in range(m.shape[1])]
204 Цикл — for i in range(m.shape[0])
205   Вызывает indices[np.where(m[i] == 1)[0][0]].append(i)
206 Возвращает [torch.as_tensor(i, dtype=torch.long, device=device) for i in indices]
```

<a id="sym-2108020"></a>

## _mask_to_indices_inclusive

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 209 · function

```
_mask_to_indices_inclusive(m, device)
```

AST · строки 209–214

```
210 Записывает в indices значение [[] for i in range(m.shape[1])]
211 Цикл — for i in range(m.shape[0])
212   Цикл — for j in np.where(m[i] == 1)[0]
213     Вызывает indices[j].append(i)
214 Возвращает [torch.as_tensor(i, dtype=torch.long, device=device) for i in indices]
```

<a id="sym-2108021"></a>

## _mask_to_indices_exclusive_np

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 217 · function

```
_mask_to_indices_exclusive_np(m)
```

AST · строки 217–221

```
218 Записывает в indices значение [[] for i in range(m.shape[1])]
219 Цикл — for i in range(m.shape[0])
220   Вызывает indices[np.where(m[i] == 1)[0][0]].append(i)
221 Возвращает [i for i in indices]
```

<a id="sym-2108022"></a>

## _mask_to_indices_inclusive_np

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 224 · function

```
_mask_to_indices_inclusive_np(m)
```

AST · строки 224–229

```
225 Записывает в indices значение [[] for i in range(m.shape[1])]
226 Цикл — for i in range(m.shape[0])
227   Цикл — for j in np.where(m[i] == 1)[0]
228     Вызывает indices[j].append(i)
229 Возвращает [i for i in indices]
```

<a id="sym-2108023"></a>

## schema_act_num

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 232 · function

```
schema_act_num(act_schema)
```

AST · строки 232–267

```
234 Записывает в act_type значение act_schema['Type']
236 Если act_type == 'Null'
237   Возвращает 0
239 Иначе, если act_type == 'Continuous'
240   Возвращает act_schema['VectorSize']
242 Иначе, если act_type == 'DiscreteExclusive'
243   Возвращает act_schema['VectorSize']
245 Иначе, если act_type == 'DiscreteInclusive'
246   Возвращает act_schema['VectorSize']
248 Иначе, если act_type == 'NamedDiscreteExclusive'
249   Возвращает act_schema['VectorSize']
251 Иначе, если act_type == 'NamedDiscreteInclusive'
252   Возвращает act_schema['VectorSize']
254 Иначе, если act_type == 'And'
255   Возвращает sum([schema_act_num(element) for element in act_schema['Elements'].values()])
257 Иначе, если act_type in ('OrExclusive', 'OrInclusive')
258   Возвращает len(act_schema['Elements']) + sum([schema_act_num(element) for element in act_schema['Elements'].values()])
260 Иначе, если act_type == 'Array'
261   Возвращает act_schema['Num'] * schema_act_num(act_schema['Element'])
263 Иначе, если act_type == 'Encoding'
264   Возвращает schema_act_num(act_schema['Element'])
266 Иначе
267   Выбрасывает исключение — raise Exception('Not Implemented')
```

<a id="sym-2108024"></a>

## log_softmax_masked

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 277 · function

```
log_softmax_masked(logits, masked, dim=-1)
```

AST · строки 277–278

```
278 Возвращает torch.log_softmax(logits + torch.log((1.0 - masked) + 1e-45), dim=dim)
```

<a id="sym-2108025"></a>

## independent_normal_entropy

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 280 · function

```
independent_normal_entropy(log_std, masked)
```

AST · строки 280–281

```
281 Возвращает (1.0 - masked) * (half_plus_half_log_2pi + log_std)
```

<a id="sym-2108026"></a>

## multinoulli_entropy

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 283 · function

```
multinoulli_entropy(logits, masked)
```

AST · строки 283–286

```
284 Записывает в log_probs значение log_softmax_masked(logits, masked, dim=-1)
285 Записывает в probs значение torch.exp(torch.clip(log_probs, None, 10))
286 Возвращает torch.where(masked == 1.0, 0.0, -(probs * log_probs))
```

<a id="sym-2108027"></a>

## bernoulli_entropy

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 288 · function

```
bernoulli_entropy(logits, masked)
```

AST · строки 288–293

```
289 Записывает в neg_prob значение torch.sigmoid(-logits)
290 Записывает в pos_prob значение torch.sigmoid(+logits)
291 Записывает в neg_log_prob значение -F.softplus(+logits)
292 Записывает в pos_log_prob значение -F.softplus(-logits)
293 Возвращает (1.0 - masked) * -(neg_log_prob * neg_prob + pos_log_prob * pos_prob)
```

<a id="sym-2108028"></a>

## schema_entropy

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 295 · function

```
schema_entropy(act_schema, act_dist, act_mod)
```

AST · строки 295–424

```
297 Записывает в act_type значение act_schema['Type']
298 Операция — assert act_schema['DistributionSize'] == act_dist.shape[1]
299 Операция — assert act_schema['ModifierSize'] == act_mod.shape[1]
301 Если act_type == 'Null'
302   Возвращает torch.zeros([len(act_dist)], device=act_dist.device)
304 Иначе, если act_type == 'Continuous'
306   Операция — assert act_schema['VectorSize'] == act_dist.shape[1]//2
308   Записывает в _, act_log_std значение act_dist[:,:act_dist.shape[1]//2], act_dist[:,act_dist.shape[1]//2:]
309   Записывает в act_mod_masked значение act_mod[:,1:1+act_dist.shape[1]//2]
311   Возвращает independent_normal_entropy(act_log_std, act_mod_masked).sum(dim=-1)
313 Иначе, если act_type == 'DiscreteExclusive'
315   Возвращает multinoulli_entropy(act_dist, act_mod[:,1:]).sum(dim=-1)
317 Иначе, если act_type == 'DiscreteInclusive'
319   Возвращает bernoulli_entropy(act_dist, act_mod[:,1:]).sum(dim=-1)
321 Иначе, если act_type == 'NamedDiscreteExclusive'
323   Возвращает multinoulli_entropy(act_dist, act_mod[:,1:]).sum(dim=-1)
325 Иначе, если act_type == 'NamedDiscreteInclusive'
327   Возвращает bernoulli_entropy(act_dist, act_mod[:,1:]).sum(dim=-1)
329 Иначе, если act_type == 'And'
331   Записывает в total значение torch.zeros_like(act_dist[:,0])
333   Записывает в offset_dist значение 0
334   Записывает в offset_mod значение 1
336   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
338     Операция — assert ei == element['Index']
339     Записывает в size_dist значение element['DistributionSize']
340     Записывает в size_mod значение element['ModifierSize']
342     Обновляет total операцией += с schema_entropy( element, act_dist[:,offset_dist:offset_dist+size_dist], act_mod[:,offset_mod:offset_mod+size_mod])
347     Обновляет offset_dist операцией += с size_dist
348     Обновляет offset_mod операцией += с size_mod
350   Операция — assert offset_dist == act_schema['DistributionSize']
351   Операция — assert offset_mod == act_schema['ModifierSize']
353   Возвращает total
355 Иначе, если act_type == 'OrExclusive'
357   Записывает в elem_num значение len(act_schema['Elements'])
358   Записывает в elem_entropy значение multinoulli_entropy(act_dist[:,-elem_num:], act_mod[:,1:1+elem_num])
360   Записывает в total значение torch.zeros_like(act_dist[:,0])
362   Записывает в offset_dist значение 0
363   Записывает в offset_mod значение 1 + elem_num
365   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
367     Операция — assert ei == element['Index']
368     Записывает в size_dist значение element['DistributionSize']
369     Записывает в size_mod значение element['ModifierSize']
371     Обновляет total операцией += с (1.0 - act_mod[:,1+ei]) * (elem_entropy[:,ei] + schema_entropy( element, act_dist[:,offset_dist:offset_dist+size_dist], act_mod[:,offset_mod:offset_mod+size_mod]))
376     Обновляет offset_dist операцией += с size_dist
377     Обновляет offset_mod операцией += с size_mod
379   Операция — assert offset_dist + elem_num == act_schema['DistributionSize']
380   Операция — assert offset_mod == act_schema['ModifierSize']
382   Возвращает total
384 Иначе, если act_type == 'OrInclusive'
386   Записывает в elem_num значение len(act_schema['Elements'])
387   Записывает в elem_entropy значение bernoulli_entropy(act_dist[:,-elem_num:], act_mod[:,1:1+elem_num])
389   Записывает в total значение torch.zeros_like(act_dist[:,0])
391   Записывает в offset_dist значение 0
392   Записывает в offset_mod значение 1 + elem_num
394   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
396     Операция — assert ei == element['Index']
397     Записывает в size_dist значение element['DistributionSize']
398     Записывает в size_mod значение element['ModifierSize']
400     Обновляет total операцией += с (1.0 - act_mod[:,1+ei]) * (elem_entropy[:,ei] + schema_entropy( element, act_dist[:,offset_dist:offset_dist+size_dist], act_mod[:,offset_mod:offset_mod+size_mod]))
405     Обновляет offset_dist операцией += с size_dist
406     Обновляет offset_mod операцией += с size_mod
408   Операция — assert offset_dist + elem_num == act_schema['DistributionSize']
409   Операция — assert offset_mod == act_schema['ModifierSize']
411   Возвращает total
413 Иначе, если act_type == 'Array'
414   Записывает в batchsize значение len(act_dist)
415   Записывает в act_dist_reshape значение act_dist.reshape([batchsize * act_schema['Num'], -1])
416   Записывает в act_mod_reshape значение act_mod[:,1:].reshape([batchsize * act_schema['Num'], -1])
417   Записывает в entropy значение schema_entropy(act_schema['Element'], act_dist_reshape, act_mod_reshape)
418   Возвращает entropy.reshape([batchsize, act_schema['Num']]).sum(dim=-1)
420 Иначе, если act_type == 'Encoding'
421   Возвращает schema_entropy(act_schema['Element'], act_dist, act_mod[:,1:])
423 Иначе
424   Выбрасывает исключение — raise Exception('Not Implemented')
```

<a id="sym-2108029"></a>

## independent_normal_log_prob

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 427 · function

```
independent_normal_log_prob(mean, log_std, value, masked)
```

AST · строки 427–430

```
428 Записывает в log_std_clipped значение torch.clip(log_std, None, 10.0)
429 Записывает в std значение torch.exp(log_std_clipped)
430 Возвращает (1.0 - masked) * (-((value - mean) ** 2) / (2 * (std ** 2)) - log_std_clipped - log_sqrt_2pi)
```

<a id="sym-2108030"></a>

## independent_laplace_log_prob

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 437 · function

```
independent_laplace_log_prob(mean, log_std, value, masked)
```

AST · строки 437–439

```
438 Записывает в std значение torch.exp(torch.clip(log_std, None, 10.0))
439 Возвращает (1.0 - masked) * (-(torch.abs(value - mean)) / std - log_std - log_2)
```

<a id="sym-2108031"></a>

## multinoulli_log_prob

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 441 · function

```
multinoulli_log_prob(logits, value, masked)
```

AST · строки 441–443

```
442 Записывает в log_probs значение log_softmax_masked(logits, masked, dim=-1)
443 Возвращает torch.where(masked == 1.0, 0.0, log_probs * value)
```

<a id="sym-2108032"></a>

## bernoulli_log_prob

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 445 · function

```
bernoulli_log_prob(logits, value, masked)
```

AST · строки 445–448

```
446 Записывает в neg_log_prob значение -F.softplus(+logits)
447 Записывает в pos_log_prob значение -F.softplus(-logits)
448 Возвращает (1.0 - masked) * (neg_log_prob * (1 - value) + pos_log_prob * value)
```

<a id="sym-2108033"></a>

## schema_log_prob

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 450 · function

```
schema_log_prob(act_schema, act_dist, act_sample, act_mod)
```

AST · строки 450–606

```
452 Записывает в act_type значение act_schema['Type']
453 Операция — assert act_schema['DistributionSize'] == act_dist.shape[1]
454 Операция — assert act_schema['VectorSize'] == act_sample.shape[1]
455 Операция — assert act_schema['ModifierSize'] == act_mod.shape[1]
457 Если act_type == 'Null'
458   Возвращает torch.zeros([len(act_dist)], device=act_dist.device)
460 Иначе, если act_type == 'Continuous'
461   Записывает в act_mean, act_log_std значение act_dist[:,:act_dist.shape[1]//2], act_dist[:,act_dist.shape[1]//2:]
462   Записывает в act_mod_masked значение act_mod[:,1:1+act_dist.shape[1]//2]
463   Операция — assert act_schema['DistributionSize'] == 2 * act_schema['VectorSize']
464   Операция — assert act_schema['ModifierSize'] == 1 + 2 * act_mean.shape[1]
465   Операция — assert act_schema['VectorSize'] == act_mean.shape[1]
466   Операция — assert act_schema['VectorSize'] == act_log_std.shape[1]
468   Возвращает independent_normal_log_prob(act_mean, act_log_std, act_sample, act_mod_masked).sum(dim=-1)
470 Иначе, если act_type == 'DiscreteExclusive'
472   Возвращает multinoulli_log_prob(act_dist, act_sample, act_mod[:,1:]).sum(dim=-1)
474 Иначе, если act_type == 'DiscreteInclusive'
476   Возвращает bernoulli_log_prob(act_dist, act_sample, act_mod[:,1:]).sum(dim=-1)
478 Иначе, если act_type == 'NamedDiscreteExclusive'
480   Возвращает multinoulli_log_prob(act_dist, act_sample, act_mod[:,1:]).sum(dim=-1)
482 Иначе, если act_type == 'NamedDiscreteInclusive'
484   Возвращает bernoulli_log_prob(act_dist, act_sample, act_mod[:,1:]).sum(dim=-1)
486 Иначе, если act_type == 'And'
488   Записывает в total значение torch.zeros_like(act_dist[:,0])
490   Записывает в dist_offset значение 0
491   Записывает в smpl_offset значение 0
492   Записывает в mod_offset значение 1
494   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
496     Операция — assert ei == element['Index']
497     Записывает в dist_size значение element['DistributionSize']
498     Записывает в smpl_size значение element['VectorSize']
499     Записывает в mod_size значение element['ModifierSize']
501     Обновляет total операцией += с schema_log_prob( element, act_dist[:,dist_offset:dist_offset+dist_size], act_sample[:,smpl_offset:smpl_offset+smpl_size], act_mod[:,mod_offset:mod_offset+mod_size])
507     Обновляет dist_offset операцией += с dist_size
508     Обновляет smpl_offset операцией += с smpl_size
509     Обновляет mod_offset операцией += с mod_size
511   Операция — assert dist_offset == act_schema['DistributionSize']
512   Операция — assert smpl_offset == act_schema['VectorSize']
513   Операция — assert mod_offset == act_schema['ModifierSize']
515   Возвращает total
517 Иначе, если act_type == 'OrExclusive'
519   Записывает в elem_num значение len(act_schema['Elements'])
520   Записывает в elem_logp значение multinoulli_log_prob(act_dist[:,-elem_num:], act_sample[:,-elem_num:], act_mod[:,1:1+elem_num])
522   В контексте — with torch.no_grad()
523     Записывает в elem_mask_np значение act_sample[:,-elem_num:].cpu().numpy()
524     Записывает в elem_indices значение _mask_to_indices_exclusive(elem_mask_np, device=act_sample.device)
526   Записывает в total значение torch.zeros_like(act_dist[:,0])
528   Записывает в dist_offset значение 0
529   Записывает в mod_offset значение 1 + elem_num
531   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
533     Операция — assert ei == element['Index']
534     Записывает в dist_size значение element['DistributionSize']
535     Записывает в smpl_size значение element['VectorSize']
536     Записывает в mod_size значение element['ModifierSize']
538     Если len(elem_indices[ei]) != 0
540       Обновляет total[elem_indices[ei]] операцией += с (1.0 - act_mod[elem_indices[ei],1+ei]) * (elem_logp[elem_indices[ei],ei] + schema_log_prob( element, act_dist[elem_indices[ei],dist_offset:dist_offset+dist_size], act_sample[elem_indices[ei],:smpl_size], act_mod[elem_indices[ei],mod_offset:mod_offset+mod_size]))
546     Обновляет dist_offset операцией += с dist_size
547     Обновляет mod_offset операцией += с mod_size
549   Операция — assert dist_offset + elem_num == act_schema['DistributionSize']
550   Операция — assert mod_offset == act_schema['ModifierSize']
552   Возвращает total
554 Иначе, если act_type == 'OrInclusive'
556   Записывает в elem_num значение len(act_schema['Elements'])
557   Записывает в elem_logp значение bernoulli_log_prob(act_dist[:,-elem_num:], act_sample[:,-elem_num:], act_mod[:,1:1+elem_num])
559   В контексте — with torch.no_grad()
560     Записывает в elem_mask_np значение act_sample[:,-elem_num:].cpu().numpy()
561     Записывает в elem_indices значение _mask_to_indices_inclusive(elem_mask_np, device=act_sample.device)
563   Записывает в total значение torch.zeros_like(act_dist[:,0])
565   Записывает в dist_offset значение 0
566   Записывает в smpl_offset значение 0
567   Записывает в mod_offset значение 1 + elem_num
569   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
571     Операция — assert ei == element['Index']
572     Записывает в dist_size значение element['DistributionSize']
573     Записывает в smpl_size значение element['VectorSize']
574     Записывает в mod_size значение element['ModifierSize']
576     Если len(elem_indices[ei]) != 0
578       Обновляет total[elem_indices[ei]] операцией += с (1.0 - act_mod[elem_indices[ei],1+ei]) * (elem_logp[elem_indices[ei],ei] + schema_log_prob( element, act_dist[elem_indices[ei],dist_offset:dist_offset+dist_size], act_sample[elem_indices[ei],smpl_offset:smpl_offset+smpl_size], act_mod[elem_indices[ei],mod_offset:mod_offset+mod_size]))
584     Обновляет dist_offset операцией += с dist_size
585     Обновляет smpl_offset операцией += с smpl_size
586     Обновляет mod_offset операцией += с mod_size
588   Операция — assert dist_offset + elem_num == act_schema['DistributionSize']
589   Операция — assert smpl_offset + elem_num == act_schema['VectorSize']
590   Операция — assert mod_offset == act_schema['ModifierSize']
592   Возвращает total
594 Иначе, если act_type == 'Array'
595   Записывает в batchsize значение len(act_dist)
596   Записывает в act_dist_reshape значение act_dist.reshape([batchsize * act_schema['Num'], -1])
597   Записывает в act_sample_reshape значение act_sample.reshape([batchsize * act_schema['Num'], -1])
598   Записывает в act_mod_reshape значение act_mod[:,1:].reshape([batchsize * act_schema['Num'], -1])
599   Записывает в logp значение schema_log_prob(act_schema['Element'], act_dist_reshape, act_sample_reshape, act_mod_reshape)
600   Возвращает logp.reshape([batchsize, act_schema['Num']]).sum(dim=-1)
602 Иначе, если act_type == 'Encoding'
603   Возвращает schema_log_prob(act_schema['Element'], act_dist, act_sample, act_mod[:,1:])
605 Иначе
606   Выбрасывает исключение — raise Exception('Not Implemented')
```

<a id="sym-2108034"></a>

## schema_regularization

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 609 · function

```
schema_regularization(act_schema, act_dist)
```

AST · строки 609–683

```
611 Записывает в act_type значение act_schema['Type']
612 Операция — assert act_schema['DistributionSize'] == act_dist.shape[1]
614 Если act_type == 'Null'
615   Возвращает torch.zeros([len(act_dist)], device=act_dist.device)
617 Иначе, если act_type == 'Continuous'
618   Записывает в act_mean, act_log_std значение act_dist[:,:act_dist.shape[1]//2], act_dist[:,act_dist.shape[1]//2:]
619   Возвращает abs(act_mean).sum(dim=-1) + abs(act_log_std).sum(dim=-1)
621 Иначе, если act_type == 'DiscreteExclusive'
622   Возвращает abs(act_dist).sum(dim=-1)
624 Иначе, если act_type == 'DiscreteInclusive'
625   Возвращает abs(act_dist).sum(dim=-1)
627 Иначе, если act_type == 'NamedDiscreteExclusive'
628   Возвращает abs(act_dist).sum(dim=-1)
630 Иначе, если act_type == 'NamedDiscreteInclusive'
631   Возвращает abs(act_dist).sum(dim=-1)
633 Иначе, если act_type == 'And'
634   Записывает в total значение torch.zeros_like(act_dist[:,0])
635   Записывает в offset значение 0
636   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
637     Операция — assert ei == element['Index']
638     Записывает в size значение element['DistributionSize']
639     Обновляет total операцией += с schema_regularization(element, act_dist[:,offset:offset+size])
640     Обновляет offset операцией += с size
641   Операция — assert offset == act_schema['DistributionSize']
643   Возвращает total
645 Иначе, если act_type == 'OrExclusive'
646   Записывает в elem_num значение len(act_schema['Elements'])
648   Записывает в total значение abs(act_dist[:,-elem_num:]).sum(dim=-1)
649   Записывает в offset значение 0
650   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
651     Операция — assert ei == element['Index']
652     Записывает в size значение element['DistributionSize']
653     Обновляет total операцией += с schema_regularization(element, act_dist[:,offset:offset+size])
654     Обновляет offset операцией += с size
655   Операция — assert offset + len(act_schema['Elements']) == act_schema['DistributionSize']
657   Возвращает total
659 Иначе, если act_type == 'OrInclusive'
660   Записывает в elem_num значение len(act_schema['Elements'])
662   Записывает в total значение abs(act_dist[:,-elem_num:]).sum(dim=-1)
663   Записывает в offset значение 0
664   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
665     Операция — assert ei == element['Index']
666     Записывает в size значение element['DistributionSize']
667     Обновляет total операцией += с schema_regularization(element, act_dist[:,offset:offset+size])
668     Обновляет offset операцией += с size
669   Операция — assert offset + len(act_schema['Elements']) == act_schema['DistributionSize']
671   Возвращает total
673 Иначе, если act_type == 'Array'
674   Записывает в batchsize значение len(act_dist)
675   Записывает в act_dist_reshape значение act_dist.reshape([batchsize * act_schema['Num'], -1])
676   Записывает в reg значение schema_regularization(act_schema['Element'], act_dist_reshape)
677   Возвращает reg.reshape([batchsize, act_schema['Num']]).sum(dim=-1)
679 Иначе, если act_type == 'Encoding'
680   Возвращает schema_regularization(act_schema['Element'], act_dist)
682 Иначе
683   Выбрасывает исключение — raise Exception('Not Implemented')
```

<a id="sym-2108035"></a>

## schema_noise_mask_action

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 686 · function

```
schema_noise_mask_action(act_schema, act_sample)
```

AST · строки 686–781

```
688 Записывает в act_type значение act_schema['Type']
689 Операция — assert act_schema['VectorSize'] == act_sample.shape[1]
691 Если act_type in ('Null', 'DiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteExclusive', 'NamedDiscreteInclusive')
692   Возвращает torch.zeros_like(act_sample)
694 Иначе, если act_type == 'Continuous'
695   Возвращает torch.ones_like(act_sample)
697 Иначе, если act_type == 'And'
699   Записывает в mask значение torch.zeros_like(act_sample)
701   Записывает в smpl_offset значение 0
703   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
705     Операция — assert ei == element['Index']
706     Записывает в smpl_size значение element['VectorSize']
708     Записывает в mask[:,smpl_offset:smpl_offset+smpl_size] значение schema_noise_mask_action( element, act_sample[:,smpl_offset:smpl_offset+smpl_size])
712     Обновляет smpl_offset операцией += с smpl_size
714   Операция — assert smpl_offset == act_schema['VectorSize']
716   Возвращает mask
718 Иначе, если act_type == 'OrExclusive'
720   Записывает в elem_num значение len(act_schema['Elements'])
722   В контексте — with torch.no_grad()
723     Записывает в elem_mask_np значение act_sample[:,-elem_num:].cpu().numpy()
724     Записывает в elem_indices значение _mask_to_indices_exclusive(elem_mask_np, device=act_sample.device)
726   Записывает в mask значение torch.zeros_like(act_sample)
728   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
730     Операция — assert ei == element['Index']
731     Записывает в smpl_size значение element['VectorSize']
733     Если len(elem_indices[ei]) != 0
735       Записывает в mask[elem_indices[ei],:smpl_size] значение schema_noise_mask_action( element, act_sample[elem_indices[ei],:smpl_size])
739   Возвращает mask
741 Иначе, если act_type == 'OrInclusive'
743   Записывает в elem_num значение len(act_schema['Elements'])
745   В контексте — with torch.no_grad()
746     Записывает в elem_mask_np значение act_sample[:,-elem_num:].cpu().numpy()
747     Записывает в elem_indices значение _mask_to_indices_inclusive(elem_mask_np, device=act_sample.device)
749   Записывает в mask значение torch.zeros_like(act_sample)
751   Записывает в smpl_offset значение 0
753   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
755     Операция — assert ei == element['Index']
756     Записывает в smpl_size значение element['VectorSize']
758     Если len(elem_indices[ei]) != 0
760       Записывает в mask[elem_indices[ei],smpl_offset:smpl_offset+smpl_size] значение schema_noise_mask_action( element, act_sample[elem_indices[ei],smpl_offset:smpl_offset+smpl_size])
764     Обновляет smpl_offset операцией += с smpl_size
766   Операция — assert smpl_offset + elem_num == act_schema['VectorSize']
768   Возвращает mask
770 Иначе, если act_type == 'Array'
771   Записывает в batchsize значение len(act_sample)
772   Записывает в elemsize значение act_schema['Element']['VectorSize']
773   Записывает в act_sample_reshape значение act_sample.reshape([batchsize * act_schema['Num'], elemsize])
774   Записывает в mask значение schema_noise_mask_action(act_schema['Element'], act_sample_reshape)
775   Возвращает mask.reshape([batchsize, act_schema['Num'] * elemsize])
777 Иначе, если act_type == 'Encoding'
778   Возвращает schema_noise_mask_action(act_schema['Element'], act_sample)
780 Иначе
781   Выбрасывает исключение — raise Exception('Not Implemented')
```

<a id="sym-2108036"></a>

## schema_noise_mask_observation

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 783 · function

```
schema_noise_mask_observation(obs_schema, obs_sample, use_scales=False)
```

AST · строки 783–911

```
785 Записывает в obs_type значение obs_schema['Type']
786 Операция — assert obs_schema['VectorSize'] == obs_sample.shape[1]
788 Если obs_type in ('Null', 'DiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteExclusive', 'NamedDiscreteInclusive')
789   Возвращает torch.zeros_like(obs_sample)
791 Иначе, если obs_type in ('Continuous', 'Sparse', 'NamedSparse')
792   Если use_scales
793     Возвращает ( torch.as_tensor(obs_schema['Scales'], dtype=torch.float32, device=obs_sample.device) * torch.ones_like(obs_sample))
796   Иначе
797     Возвращает torch.ones_like(obs_sample)
799 Иначе, если obs_type == 'And'
801   Записывает в mask значение torch.zeros_like(obs_sample)
803   Записывает в smpl_offset значение 0
805   Цикл — for ei, element in enumerate(obs_schema['Elements'].values())
807     Операция — assert ei == element['Index']
808     Записывает в smpl_size значение element['VectorSize']
810     Записывает в mask[:,smpl_offset:smpl_offset+smpl_size] значение schema_noise_mask_observation( element, obs_sample[:,smpl_offset:smpl_offset+smpl_size], use_scales)
815     Обновляет smpl_offset операцией += с smpl_size
817   Операция — assert smpl_offset == obs_schema['VectorSize']
819   Возвращает mask
821 Иначе, если obs_type == 'OrExclusive'
823   Записывает в elem_num значение len(obs_schema['Elements'])
825   В контексте — with torch.no_grad()
826     Записывает в elem_mask_np значение obs_sample[:,-elem_num:].cpu().numpy()
827     Записывает в elem_indices значение _mask_to_indices_exclusive(elem_mask_np, device=obs_sample.device)
829   Записывает в mask значение torch.zeros_like(obs_sample)
831   Цикл — for ei, element in enumerate(obs_schema['Elements'].values())
833     Операция — assert ei == element['Index']
834     Записывает в smpl_size значение element['VectorSize']
836     Если len(elem_indices[ei]) != 0
838       Записывает в mask[elem_indices[ei],:smpl_size] значение schema_noise_mask_observation( element, obs_sample[elem_indices[ei],:smpl_size], use_scales)
843   Возвращает mask
845 Иначе, если obs_type == 'OrInclusive'
847   Записывает в elem_num значение len(obs_schema['Elements'])
849   В контексте — with torch.no_grad()
850     Записывает в elem_mask_np значение obs_sample[:,-elem_num:].cpu().numpy()
851     Записывает в elem_indices значение _mask_to_indices_inclusive(elem_mask_np, device=obs_sample.device)
853   Записывает в mask значение torch.zeros_like(obs_sample)
855   Записывает в smpl_offset значение 0
857   Цикл — for ei, element in enumerate(obs_schema['Elements'].values())
859     Операция — assert ei == element['Index']
860     Записывает в smpl_size значение element['VectorSize']
862     Если len(elem_indices[ei]) != 0
864       Записывает в mask[elem_indices[ei],smpl_offset:smpl_offset+smpl_size] значение schema_noise_mask_observation( element, obs_sample[elem_indices[ei],smpl_offset:smpl_offset+smpl_size], use_scales)
869     Обновляет smpl_offset операцией += с smpl_size
871   Операция — assert smpl_offset + elem_num == obs_schema['VectorSize']
873   Возвращает mask
875 Иначе, если obs_type == 'Array'
876   Записывает в batchsize значение len(obs_sample)
877   Записывает в elemsize значение obs_schema['Element']['VectorSize']
878   Записывает в obs_sample_reshape значение obs_sample.reshape([batchsize * obs_schema['Num'], elemsize])
879   Записывает в mask значение schema_noise_mask_observation(obs_schema['Element'], obs_sample_reshape, use_scales)
880   Возвращает mask.reshape([batchsize, obs_schema['Num'] * elemsize])
882 Иначе, если obs_type == 'Set'
883   Записывает в batchsize значение len(obs_sample)
884   Записывает в elemsize значение obs_schema['Element']['VectorSize']
885   Записывает в maxnum значение obs_schema['MaxNum']
887   Записывает в mask значение torch.zeros_like(obs_sample)
889   В контексте — with torch.no_grad()
890     Записывает в elemnum значение obs_sample[:,-maxnum:].cpu().numpy().astype(np.int32).sum(axis=-1)
892   Записывает в smpl_offset значение 0
894   Цикл — for ei in range(maxnum)
896     Записывает в mask[ei < elemnum,smpl_offset:smpl_offset+elemsize] значение schema_noise_mask_observation( obs_schema['Element'], obs_sample[ei < elemnum,smpl_offset:smpl_offset+elemsize], use_scales)
901     Обновляет smpl_offset операцией += с elemsize
903   Операция — assert smpl_offset + maxnum == obs_schema['VectorSize']
905   Возвращает mask
907 Иначе, если obs_type == 'Encoding'
908   Возвращает schema_noise_mask_observation(obs_schema['Element'], obs_sample, use_scales)
910 Иначе
911   Выбрасывает исключение — raise Exception('Not Implemented')
```

<a id="sym-2108037"></a>

## __init__

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 917 · function

```
__init__(self)
```

AST · строки 917–918

```
918 Операция — pass
```

<a id="sym-2108038"></a>

## get_network

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 921 · function

```
get_network(self, network_id:int)
```

AST · строки 921–922

```
922 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108039"></a>

## set_network

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 925 · function

```
set_network(self, network_id:int, network:torch.nn.Module, version:int)
```

AST · строки 925–926

```
926 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108040"></a>

## receive_experience

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 929 · function

```
receive_experience(self, replay_buffer_id:int, trim_episode_start:int = 0, trim_episode_end:int = 0)
```

AST · строки 929–930

```
930 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108041"></a>

## send_network

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 933 · function

```
send_network(self, network_id:int, network:torch.nn.Module, version:int)
```

AST · строки 933–934

```
934 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108042"></a>

## send_complete

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 937 · function

```
send_complete(self)
```

AST · строки 937–938

```
938 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108043"></a>

## send_ping

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 941 · function

```
send_ping(self)
```

AST · строки 941–942

```
942 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108044"></a>

## has_stop

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 945 · function

```
has_stop(self)
```

AST · строки 945–946

```
946 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108045"></a>

## receive_stop

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 949 · function

```
receive_stop(self)
```

AST · строки 949–950

```
950 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108046"></a>

## get_batch_size

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 953 · function

```
get_batch_size(self)
```

AST · строки 953–954

```
954 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108047"></a>

## __init__

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 960 · function

```
__init__(self, config)
```

AST · строки 960–964

```
961 Записывает в self.config значение config
962 Записывает в self.tracker значение None
963 Записывает в self.tracker_class значение None
964 Записывает в self.tracking значение True
```

<a id="sym-2108048"></a>

## initialize_tracker

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 967 · function

```
initialize_tracker(self)
```

AST · строки 967–968

```
968 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108049"></a>

## track

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 971 · function

```
track(self, data: list)
```

AST · строки 971–972

```
972 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108050"></a>

## track_snapshots

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 975 · function

```
track_snapshots(self, data: list, dir: str)
```

AST · строки 975–976

```
976 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108051"></a>

## track_dict

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 979 · function

```
track_dict(self, data: dict, name: str)
```

AST · строки 979–980

```
980 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108052"></a>

## close

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 983 · function

```
close(self)
```

AST · строки 983–984

```
984 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108053"></a>

## __init__

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 988 · function

```
__init__(self, config)
```

AST · строки 988–989

```
989 Вызывает super().__init__(config)
```

<a id="sym-2108054"></a>

## initialize_tracker

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 991 · function

```
initialize_tracker(self)
```

AST · строки 991–1003

```
992 Защищённый блок — try
993   Операция — from torch.utils.tensorboard import SummaryWriter
994   Записывает в self.tracker_class значение SummaryWriter
995   Обработчик исключения — except ImportError as e
996     Вызывает logger.warning('Failed to Load TensorBoard: %s. Please add manually to site-packages.' % str(e))
997     Записывает в self.config['UseTensorBoard'] значение False
998     Записывает в self.tracking значение False
1000 Если self.tracking
1001   Записывает в self.tracker значение self.tracker_class( log_dir=self.config['TempDirectory'] + "/TensorBoard/runs/" + self.config['TaskName'] + "_" + self.config['TrainerMethod'] + "_" + self.config['CommunicationType'] + "_" + self.config['TimeStamp'], max_queue=1000)
```

<a id="sym-2108055"></a>

## track

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1005 · function

```
track(self, data: list)
```

AST · строки 1005–1009

```
1006 Если self.tracking
1007   Цикл — for d in data
1008     Записывает в key, value, step значение d
1009     Вызывает self.tracker.add_scalar(key, value, step)
```

<a id="sym-2108056"></a>

## track_dict

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1011 · function

```
track_dict(self, data: dict, name: str)
```

AST · строки 1011–1012

```
1012 Операция — pass
```

<a id="sym-2108057"></a>

## track_snapshots

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1014 · function

```
track_snapshots(self, data: list, dir: str)
```

AST · строки 1014–1015

```
1015 Операция — pass
```

<a id="sym-2108058"></a>

## close

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1017 · function

```
close(self)
```

AST · строки 1017–1018

```
1018 Операция — pass
```

<a id="sym-2108059"></a>

## __init__

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1022 · function

```
__init__(self, config)
```

AST · строки 1022–1023

```
1023 Вызывает super().__init__(config)
```

<a id="sym-2108060"></a>

## initialize_tracker

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1026 · function

```
initialize_tracker(self)
```

AST · строки 1026–1043

```
1027 Защищённый блок — try
1028   Операция — import mlflow
1029   Записывает в tracking_uri значение self.config.get('MLflowTrackingUri')
1031   Вызывает logger.info(f'Logging to MLflow Uri {tracking_uri}...')
1032   Записывает в self.tracker значение mlflow
1033   Вызывает mlflow.set_tracking_uri(tracking_uri)
1034   Обработчик исключения — except ImportError as e
1035     Вызывает logger.warning('Failed to Load MLflow : %s. Please add manually to site-packages.' % str(e))
1036     Записывает в self.config['UseMLflow'] значение False
1037     Записывает в self.tracking значение False
1040 Если self.tracking
1041   Вызывает self.tracker.set_experiment(self.config["TaskName"])
1042   Вызывает self.tracker.start_run(run_name=self.config.get("RunName"))
1043   Вызывает self.tracker.log_params(self.config)
```

<a id="sym-2108061"></a>

## track_dict

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1045 · function

```
track_dict(self, data: dict, name: str)
```

AST · строки 1045–1046

```
1046 Вызывает self.tracker.log_dict(data, name)
```

<a id="sym-2108062"></a>

## track

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1048 · function

```
track(self, data: list)
```

AST · строки 1048–1052

```
1049 Если self.tracking
1050   Цикл — for d in data
1051     Записывает в key, value, step значение d
1052     Вызывает self.tracker.log_metric(key, value, step)
```

<a id="sym-2108063"></a>

## track_snapshots

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1054 · function

```
track_snapshots(self, data: list, dir: str)
```

AST · строки 1054–1057

```
1055 Если self.tracking
1056   Цикл — for d in data
1057     Вызывает self.tracker.log_artifact(d, dir)
```

<a id="sym-2108064"></a>

## close

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1059 · function

```
close(self)
```

AST · строки 1059–1061

```
1060 Если self.tracking
1061   Вызывает self.tracker.end_run()
```

<a id="sym-2108065"></a>

## get_experiment_trackers

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1064 · function

```
get_experiment_trackers(config)
```

AST · строки 1064–1075

```
1065 Записывает в trackers значение []
1067 Если config['UseTensorBoard']
1068   Вызывает trackers.append(TensorboardTracker(config))
1070 Если config['UseMLflow']
1071   Вызывает trackers.append(MLFlowTracker(config))
1073 Если not trackers
1074   Вызывает logger.warning('No experiment tracker selected.')
1075 Возвращает trackers
```

<a id="sym-2108066"></a>

## get_alive_threads

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1077 · function

```
get_alive_threads(threads)
```

AST · строки 1077–1078

```
1078 Возвращает [t for t in threads if t.is_alive()]
```

<a id="sym-2108067"></a>

## get_merged_buffer

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1081 · function

```
get_merged_buffer(buffers)
```

AST · строки 1081–1092

```
1082 Записывает в merged_buffer значение { 'obs': [np.concatenate(obs) for obs in zip(*[buffer['obs'] for buffer in buffers])], 'obs_next': [np.concatenate(obs_next) for obs_next in zip(*[buffer['obs_next'] for buffer in buffers])], 'act': [np.concatenate(act) for act in zip(*[buffer['act'] for buffer in buffers])], 'mod': [np.concatenate(mod) for mod in zip(*[buffer['mod'] for buffer in buffers])], 'mem': [np.concatenate(mem) for mem in zip(*[buffer['mem'] for buffer in buffers])], 'mem_next': [np.concatenate(mem_next) for mem_next in zip(*[buffer['mem_next'] for buffer in buffers])], 'rew': [np.concatenate(rew) for rew in zip(*[buffer['rew'] for buffer in buffers])], 'terminated': np.concatenate([buffer['terminated'] for buffer in buffers]), 'truncated': np.concatenate([buffer['truncated'] for buffer in buffers]),}
1092 Возвращает merged_buffer
```

<a id="sym-2108068"></a>

## get_merged_stats

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1095 · function

```
get_merged_stats(stats)
```

AST · строки 1095–1101

```
1096 Записывает в ep_lengths значение [stat['experience/avg_episode_length'] for stat in stats]
1097 Записывает в merged_stats значение { 'experience/avg_reward': [sum(rew) / len(rew) for rew in zip(*[stat['experience/avg_reward'] for stat in stats])], 'experience/avg_reward_sum': [sum(rew) / len(rew) for rew in zip(*[stat['experience/avg_reward_sum'] for stat in stats])], 'experience/avg_episode_length': sum(ep_lengths) / len(ep_lengths),}
1101 Возвращает merged_stats
```

<a id="sym-2108069"></a>

## build_network

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1104 · function

```
build_network(device)
```

AST · строки 1104–1117

```
1105 Если device.lower() == 'gpu'
1106   Если torch.cuda.is_available()
1107     Записывает в device значение 'cuda'
1108   Иначе
1109     Вызывает logger.warning('GPU does not support CUDA. Defaulting to CPU training.')
1110     Записывает в device значение 'cpu'
1111 Иначе, если device.lower() == 'cpu'
1112   Записывает в device значение 'cpu'
1113 Иначе
1114   Вызывает logger.warning('Unknown training device "%s". Defaulting to CPU training.' % device)
1116 Операция — from nne_runtime_basic_cpu_pytorch import NeuralNetwork
1117 Возвращает NeuralNetwork(device=device)
```

<a id="sym-2108070"></a>

## schema_annotate_normalization_action

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1119 · function

```
schema_annotate_normalization_action(act_schema, act_sample, std_eps=0.001)
```

AST · строки 1119–1214

```
1122 Записывает в act_type значение act_schema['Type']
1123 Операция — assert act_schema['VectorSize'] == act_sample.shape[1]
1125 Если act_type in ('Null', 'DiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteExclusive', 'NamedDiscreteInclusive')
1126   Завершает вызов без значения
1128 Иначе, если act_type == 'Continuous'
1129   Записывает в normalization_option значение act_schema.get('Normalization', 'Manual')
1131   Если normalization_option == 'Manual'
1132     Завершает вызов без значения
1134   Иначе, если normalization_option == 'AutoShared'
1135     Записывает в std значение np.maximum(act_sample.std(), std_eps)
1136     Записывает в mean значение act_sample.mean(axis=0)
1137     Записывает в act_schema['Scales'] значение [float(std)] * act_schema['VectorSize']
1138     Записывает в act_schema['Offsets'] значение mean.tolist()
1140   Иначе, если normalization_option == 'AutoDimensionAverage'
1141     Записывает в std значение np.maximum(act_sample.std(axis=0).mean(), std_eps)
1142     Записывает в mean значение act_sample.mean(axis=0)
1143     Записывает в act_schema['Scales'] значение [float(std)] * act_schema['VectorSize']
1144     Записывает в act_schema['Offsets'] значение mean.tolist()
1146   Иначе, если normalization_option == 'AutoPerDimension'
1147     Записывает в std значение np.maximum(act_sample.std(axis=0), std_eps)
1148     Записывает в mean значение act_sample.mean(axis=0)
1149     Записывает в act_schema['Scales'] значение std.tolist()
1150     Записывает в act_schema['Offsets'] значение mean.tolist()
1152   Иначе
1153     Выбрасывает исключение — raise NotImplementedError
1155 Иначе, если act_type == 'And'
1156   Записывает в smpl_offset значение 0
1157   Цикл — for _ , element in act_schema['Elements'].items()
1158     Записывает в smpl_size значение element['VectorSize']
1159     Вызывает schema_annotate_normalization_action(element, act_sample[:, smpl_offset:smpl_offset+smpl_size], std_eps)
1160     Обновляет smpl_offset операцией += с smpl_size
1161   Операция — assert smpl_offset == act_schema['VectorSize']
1163 Иначе, если act_type == 'Array'
1164   Записывает в num_samples значение act_sample.shape[0]
1165   Записывает в num_elements значение act_schema['Num']
1166   Записывает в elem_size значение act_schema['Element']['VectorSize']
1167   Записывает в data_reshape значение act_sample.reshape([num_samples * num_elements, elem_size])
1168   Вызывает schema_annotate_normalization_action(act_schema['Element'], data_reshape, std_eps)
1170 Иначе, если act_type == 'OrExclusive'
1172   Записывает в elem_num значение len(act_schema['Elements'])
1173   Записывает в elem_indices значение _mask_to_indices_exclusive_np(act_sample[:,-elem_num:])
1175   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
1177     Операция — assert ei == element['Index']
1178     Записывает в smpl_size значение element['VectorSize']
1180     Если len(elem_indices[ei]) != 0
1182       Вызывает schema_annotate_normalization_action( element, act_sample[elem_indices[ei],:smpl_size], std_eps)
1187 Иначе, если act_type == 'OrInclusive'
1189   Записывает в elem_num значение len(act_schema['Elements'])
1190   Записывает в elem_indices значение _mask_to_indices_inclusive_np(act_sample[:,-elem_num:])
1192   Записывает в smpl_offset значение 0
1194   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
1196     Операция — assert ei == element['Index']
1197     Записывает в smpl_size значение element['VectorSize']
1199     Если len(elem_indices[ei]) != 0
1201       Вызывает schema_annotate_normalization_action( element, act_sample[elem_indices[ei],smpl_offset:smpl_offset+smpl_size], std_eps)
1206     Обновляет smpl_offset операцией += с smpl_size
1208   Операция — assert smpl_offset + elem_num == act_schema['VectorSize']
1210 Иначе, если act_type == 'Encoding'
1211   Вызывает schema_annotate_normalization_action(act_schema['Element'], act_sample, std_eps)
1213 Иначе
1214   Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108071"></a>

## schema_annotate_normalization_observation

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1217 · function

```
schema_annotate_normalization_observation(obs_schema, obs_sample, std_eps=0.001)
```

AST · строки 1217–1331

```
1220 Записывает в obs_type значение obs_schema['Type']
1221 Операция — assert obs_schema['VectorSize'] == obs_sample.shape[1]
1223 Если obs_type in ('Null', 'DiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteExclusive', 'NamedDiscreteInclusive', 'Conv1d', 'Conv2d')
1224   Завершает вызов без значения
1226 Иначе, если obs_type in ('Continuous', 'Sparse', 'NamedSparse')
1227   Записывает в normalization_option значение obs_schema.get('Normalization', 'Manual')
1229   Если normalization_option == 'Manual'
1230     Завершает вызов без значения
1232   Иначе, если normalization_option == 'AutoShared'
1233     Записывает в std значение np.maximum(obs_sample.std(), std_eps)
1234     Записывает в mean значение obs_sample.mean(axis=0)
1235     Записывает в obs_schema['Scales'] значение [float(std)] * obs_schema['VectorSize']
1236     Записывает в obs_schema['Offsets'] значение mean.tolist()
1238   Иначе, если normalization_option == 'AutoDimensionAverage'
1239     Записывает в std значение np.maximum(obs_sample.std(axis=0).mean(), std_eps)
1240     Записывает в mean значение obs_sample.mean(axis=0)
1241     Записывает в obs_schema['Scales'] значение [float(std)] * obs_schema['VectorSize']
1242     Записывает в obs_schema['Offsets'] значение mean.tolist()
1244   Иначе, если normalization_option == 'AutoPerDimension'
1245     Записывает в std значение np.maximum(obs_sample.std(axis=0), std_eps)
1246     Записывает в mean значение obs_sample.mean(axis=0)
1247     Записывает в obs_schema['Scales'] значение std.tolist()
1248     Записывает в obs_schema['Offsets'] значение mean.tolist()
1250   Иначе
1251     Выбрасывает исключение — raise NotImplementedError
1253 Иначе, если obs_type == 'And'
1254   Записывает в smpl_offset значение 0
1255   Цикл — for _ , element in obs_schema['Elements'].items()
1256     Записывает в smpl_size значение element['VectorSize']
1257     Вызывает schema_annotate_normalization_observation(element, obs_sample[:, smpl_offset:smpl_offset+smpl_size], std_eps)
1258     Обновляет smpl_offset операцией += с smpl_size
1259   Операция — assert smpl_offset == obs_schema['VectorSize']
1261 Иначе, если obs_type == 'Encoding'
1262   Вызывает schema_annotate_normalization_observation(obs_schema['Element'], obs_sample, std_eps)
1264 Иначе, если obs_type == 'Array'
1265   Записывает в num_samples значение obs_sample.shape[0]
1266   Записывает в num_elements значение obs_schema['Num']
1267   Записывает в elem_size значение obs_schema['Element']['VectorSize']
1268   Записывает в data_reshape значение obs_sample.reshape([num_samples * num_elements, elem_size])
1269   Вызывает schema_annotate_normalization_observation(obs_schema['Element'], data_reshape, std_eps)
1271 Иначе, если obs_type == 'OrExclusive'
1273   Записывает в elem_num значение len(obs_schema['Elements'])
1274   Записывает в elem_indices значение _mask_to_indices_exclusive_np(obs_sample[:,-elem_num:])
1276   Цикл — for ei, element in enumerate(obs_schema['Elements'].values())
1278     Операция — assert ei == element['Index']
1279     Записывает в smpl_size значение element['VectorSize']
1281     Если len(elem_indices[ei]) != 0
1283       Вызывает schema_annotate_normalization_observation( element, obs_sample[elem_indices[ei],:smpl_size], std_eps)
1288 Иначе, если obs_type == 'OrInclusive'
1290   Записывает в elem_num значение len(obs_schema['Elements'])
1291   Записывает в elem_indices значение _mask_to_indices_inclusive_np(obs_sample[:,-elem_num:])
1293   Записывает в smpl_offset значение 0
1295   Цикл — for ei, element in enumerate(obs_schema['Elements'].values())
1297     Операция — assert ei == element['Index']
1298     Записывает в smpl_size значение element['VectorSize']
1300     Если len(elem_indices[ei]) != 0
1302       Вызывает schema_annotate_normalization_observation( element, obs_sample[elem_indices[ei],smpl_offset:smpl_offset+smpl_size], std_eps)
1307     Обновляет smpl_offset операцией += с smpl_size
1309   Операция — assert smpl_offset + elem_num == obs_schema['VectorSize']
1311 Иначе, если obs_type == 'Set'
1312   Записывает в batchsize значение len(obs_sample)
1313   Записывает в elemsize значение obs_schema['Element']['VectorSize']
1314   Записывает в maxnum значение obs_schema['MaxNum']
1315   Записывает в elemnum значение obs_sample[:,-maxnum:].astype(np.int32).sum(axis=-1)
1317   Записывает в smpl_offset значение 0
1319   Цикл — for ei in range(maxnum)
1321     Вызывает schema_annotate_normalization_observation( obs_schema['Element'], obs_sample[ei < elemnum,smpl_offset:smpl_offset+elemsize], std_eps)
1326     Обновляет smpl_offset операцией += с elemsize
1328   Операция — assert smpl_offset + maxnum == obs_schema['VectorSize']
1330 Иначе
1331   Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108072"></a>

## schema_normalize_action

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1335 · function

```
schema_normalize_action(act_schema, act_sample)
```

AST · строки 1335–1422

```
1338 Записывает в act_type значение act_schema['Type']
1339 Операция — assert act_schema['VectorSize'] == act_sample.shape[1]
1341 Если act_type in ('Null', 'DiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteExclusive', 'NamedDiscreteInclusive')
1342   Возвращает act_sample
1344 Иначе, если act_type == 'Continuous'
1345   Записывает в normalization_option значение act_schema.get('Normalization', 'Manual')
1347   Если normalization_option == 'Manual'
1348     Возвращает act_sample
1350   Иначе
1351     Возвращает (act_sample - np.asarray(act_schema['Offsets'])) / np.asarray(act_schema['Scales'])
1353 Иначе, если act_type == 'And'
1355   Записывает в normalized значение act_sample.copy()
1357   Записывает в smpl_offset значение 0
1358   Цикл — for _, element in act_schema['Elements'].items()
1359     Записывает в smpl_size значение element['VectorSize']
1360     Записывает в normalized[:, smpl_offset:smpl_offset+smpl_size] значение schema_normalize_action(element, act_sample[:, smpl_offset:smpl_offset+smpl_size])
1361     Обновляет smpl_offset операцией += с smpl_size
1362   Операция — assert smpl_offset == act_schema['VectorSize']
1364   Возвращает normalized
1366 Иначе, если act_type == 'Encoding'
1367   Возвращает schema_normalize_action(act_schema['Element'], act_sample)
1369 Иначе, если act_type == 'Array'
1370   Записывает в num_samples значение act_sample.shape[0]
1371   Записывает в num_elements значение act_schema['Num']
1372   Записывает в elem_size значение act_schema['Element']['VectorSize']
1373   Возвращает schema_normalize_action(act_schema['Element'], act_sample.reshape([num_samples * num_elements, elem_size])).reshape([num_samples, num_elements * elem_size])
1375 Иначе, если act_type == 'OrExclusive'
1377   Записывает в elem_num значение len(act_schema['Elements'])
1378   Записывает в elem_indices значение _mask_to_indices_exclusive_np(act_sample[:,-elem_num:])
1380   Записывает в normalized значение act_sample.copy()
1382   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
1384     Операция — assert ei == element['Index']
1385     Записывает в smpl_size значение element['VectorSize']
1387     Если len(elem_indices[ei]) != 0
1389       Записывает в normalized[elem_indices[ei],:smpl_size] значение schema_normalize_action( element, act_sample[elem_indices[ei],:smpl_size])
1393   Возвращает normalized
1395 Иначе, если act_type == 'OrInclusive'
1397   Записывает в elem_num значение len(act_schema['Elements'])
1398   Записывает в elem_indices значение _mask_to_indices_inclusive_np(act_sample[:,-elem_num:])
1400   Записывает в normalized значение act_sample.copy()
1402   Записывает в smpl_offset значение 0
1404   Цикл — for ei, element in enumerate(act_schema['Elements'].values())
1406     Операция — assert ei == element['Index']
1407     Записывает в smpl_size значение element['VectorSize']
1409     Если len(elem_indices[ei]) != 0
1411       Записывает в normalized[elem_indices[ei],smpl_offset:smpl_offset+smpl_size] значение schema_normalize_action( element, act_sample[elem_indices[ei],smpl_offset:smpl_offset+smpl_size])
1415     Обновляет smpl_offset операцией += с smpl_size
1417   Операция — assert smpl_offset + elem_num == act_schema['VectorSize']
1419   Возвращает normalized
1421 Иначе
1422   Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108073"></a>

## schema_normalize_observation

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1425 · function

```
schema_normalize_observation(obs_schema, obs_sample)
```

AST · строки 1425–1534

```
1428 Записывает в obs_type значение obs_schema['Type']
1429 Операция — assert obs_schema['VectorSize'] == obs_sample.shape[1]
1431 Если obs_type in ('Null', 'DiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteExclusive', 'NamedDiscreteInclusive', 'Conv1d', 'Conv2d')
1432   Возвращает obs_sample
1434 Иначе, если obs_type in ('Continuous', 'Sparse', 'NamedSparse')
1435   Записывает в normalization_option значение obs_schema.get('Normalization', 'Manual')
1437   Если normalization_option == 'Manual'
1438     Возвращает obs_sample
1440   Иначе
1441     Возвращает (obs_sample - np.asarray(obs_schema['Offsets'])) / np.asarray(obs_schema['Scales'])
1443 Иначе, если obs_type == 'And'
1445   Записывает в normalized значение obs_sample.copy()
1447   Записывает в smpl_offset значение 0
1448   Цикл — for _, element in obs_schema['Elements'].items()
1449     Записывает в smpl_size значение element['VectorSize']
1450     Записывает в normalized[:,smpl_offset:smpl_offset+smpl_size] значение schema_normalize_observation(element, obs_sample[:, smpl_offset:smpl_offset+smpl_size])
1451     Обновляет smpl_offset операцией += с smpl_size
1452   Операция — assert smpl_offset == obs_schema['VectorSize']
1454   Возвращает normalized
1456 Иначе, если obs_type == 'Encoding'
1457   Возвращает schema_normalize_observation(obs_schema['Element'], obs_sample)
1459 Иначе, если obs_type == 'Array'
1460   Записывает в num_samples значение obs_sample.shape[0]
1461   Записывает в num_elements значение obs_schema['Num']
1462   Записывает в elem_size значение obs_schema['Element']['VectorSize']
1463   Возвращает schema_normalize_observation(obs_schema['Element'], obs_sample.reshape([num_samples * num_elements, elem_size])).reshape([num_samples, num_elements * elem_size])
1465 Иначе, если obs_type == 'OrExclusive'
1467   Записывает в elem_num значение len(obs_schema['Elements'])
1468   Записывает в elem_indices значение _mask_to_indices_exclusive_np(obs_sample[:,-elem_num:])
1470   Записывает в normalized значение obs_sample.copy()
1472   Цикл — for ei, element in enumerate(obs_schema['Elements'].values())
1474     Операция — assert ei == element['Index']
1475     Записывает в smpl_size значение element['VectorSize']
1477     Если len(elem_indices[ei]) != 0
1479       Записывает в normalized[elem_indices[ei],:smpl_size] значение schema_normalize_observation( element, obs_sample[elem_indices[ei],:smpl_size])
1483   Возвращает normalized
1485 Иначе, если obs_type == 'OrInclusive'
1487   Записывает в elem_num значение len(obs_schema['Elements'])
1488   Записывает в elem_indices значение _mask_to_indices_inclusive_np(obs_sample[:,-elem_num:])
1490   Записывает в normalized значение obs_sample.copy()
1492   Записывает в smpl_offset значение 0
1494   Цикл — for ei, element in enumerate(obs_schema['Elements'].values())
1496     Операция — assert ei == element['Index']
1497     Записывает в smpl_size значение element['VectorSize']
1499     Если len(elem_indices[ei]) != 0
1501       Записывает в normalized[elem_indices[ei],smpl_offset:smpl_offset+smpl_size] значение schema_normalize_observation( element, obs_sample[elem_indices[ei],smpl_offset:smpl_offset+smpl_size])
1505     Обновляет smpl_offset операцией += с smpl_size
1507   Операция — assert smpl_offset + elem_num == obs_schema['VectorSize']
1509   Возвращает normalized
1511 Иначе, если obs_type == 'Set'
1512   Записывает в batchsize значение len(obs_sample)
1513   Записывает в elemsize значение obs_schema['Element']['VectorSize']
1514   Записывает в maxnum значение obs_schema['MaxNum']
1515   Записывает в elemnum значение obs_sample[:,-maxnum:].astype(np.int32).sum(axis=-1)
1517   Записывает в normalized значение obs_sample.copy()
1519   Записывает в smpl_offset значение 0
1521   Цикл — for ei in range(maxnum)
1523     Записывает в normalized[ei < elemnum,smpl_offset:smpl_offset+elemsize] значение schema_normalize_observation( obs_schema['Element'], obs_sample[ei < elemnum,smpl_offset:smpl_offset+elemsize])
1527     Обновляет smpl_offset операцией += с elemsize
1529   Операция — assert smpl_offset + maxnum == obs_schema['VectorSize']
1531   Возвращает normalized
1533 Иначе
1534   Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108074"></a>

## schema_write_norm_to_network

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1537 · function

```
schema_write_norm_to_network(obs_schema, module)
```

AST · строки 1537–1576

```
1539 Записывает в obs_type значение obs_schema['Type']
1541 Если obs_type in ('Continuous', 'Sparse', 'NamedSparse')
1542   Операция — from nne_runtime_basic_cpu_pytorch import Denormalize
1543   Операция — assert isinstance(module, Denormalize)
1545   Записывает в normalization_option значение obs_schema.get('Normalization', 'Manual')
1547   Если normalization_option == 'Manual'
1548     Завершает вызов без значения
1550   Иначе
1551     Если 'Scales' in obs_schema and 'Offsets' in obs_schema
1552       В контексте — with torch.no_grad()
1553         Записывает в scales значение torch.tensor(obs_schema['Scales'], dtype=torch.float32, device=module.std.device)
1554         Записывает в offsets значение torch.tensor(obs_schema['Offsets'], dtype=torch.float32, device=module.mean.device)
1555         Записывает в module.std.data[:] значение 1 / scales
1556         Записывает в module.mean.data[:] значение - offsets / scales
1558 Иначе, если obs_type == 'And'
1559   Цикл — for sublayer, subelement in zip(module.layers, obs_schema['Elements'].values())
1560     Вызывает schema_write_norm_to_network(subelement, sublayer)
1562 Иначе, если obs_type == 'Encoding'
1563   Вызывает schema_write_norm_to_network(obs_schema['Element'], module[0])
1565 Иначе, если obs_type == 'Array' or obs_type == 'Set'
1566   Вызывает schema_write_norm_to_network(obs_schema['Element'], module.sublayer)
1568 Иначе, если obs_type in ('DiscreteExclusive', 'NamedDiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteInclusive', 'Null', 'Conv2d', 'Conv1d')
1569   Завершает вызов без значения
1571 Иначе, если obs_type in ('OrExclusive', 'OrInclusive')
1572   Цикл — for sublayer, subelement in zip(module.sublayers, obs_schema['Elements'].values())
1573     Вызывает schema_write_norm_to_network(subelement, sublayer)
1575 Иначе
1576   Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108075"></a>

## schema_write_denorm_to_network

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1578 · function

```
schema_write_denorm_to_network(act_schema, module, decoder_type=DecoderType.DIRECT)
```

AST · строки 1578–1640

```
1581 Записывает в act_type значение act_schema['Type']
1583 Если act_type == 'Continuous'
1584   Операция — from nne_runtime_basic_cpu_pytorch import Denormalize
1585   Операция — assert isinstance(module, Denormalize), f"Expected Denormalize, got {type(module).__name__}"
1587   Записывает в normalization_option значение act_schema.get('Normalization', 'Manual')
1589   Если normalization_option == 'Manual'
1590     Завершает вызов без значения
1592   Иначе
1593     Если 'Scales' in act_schema and 'Offsets' in act_schema
1594       В контексте — with torch.no_grad()
1595         Записывает в scales значение torch.tensor(act_schema['Scales'], dtype=torch.float32, device=module.std.device)
1596         Записывает в offsets значение torch.tensor(act_schema['Offsets'], dtype=torch.float32, device=module.mean.device)
1598         Если decoder_type == DecoderType.DIRECT
1600           Записывает в module.std.data[:] значение scales
1601           Записывает в module.mean.data[:] значение offsets
1602         Иначе, если decoder_type == DecoderType.DISTRIBUTION
1604           Записывает в n значение len(scales)
1607           Записывает в module.std.data[:n] значение scales
1608           Записывает в module.mean.data[:n] значение offsets
1613           Записывает в module.std.data[n:] значение 1.0
1614           Записывает в module.mean.data[n:] значение torch.log(scales)
1616 Иначе, если act_type == 'And'
1617   Цикл — for sublayer, subelement in zip(module.layers, act_schema['Elements'].values())
1618     Вызывает schema_write_denorm_to_network(subelement, sublayer, decoder_type)
1620 Иначе, если act_type == 'Encoding'
1621   Если decoder_type == DecoderType.DISTRIBUTION
1624     Вызывает schema_write_denorm_to_network(act_schema['Element'], module[-1], decoder_type)
1625   Иначе
1627     Вызывает schema_write_denorm_to_network(act_schema['Element'], module, decoder_type)
1629 Иначе, если act_type == 'Array'
1630   Вызывает schema_write_denorm_to_network(act_schema['Element'], module.sublayer, decoder_type)
1632 Иначе, если act_type in ('DiscreteExclusive', 'NamedDiscreteExclusive', 'DiscreteInclusive', 'NamedDiscreteInclusive', 'Null', 'Conv2d', 'Conv1d')
1633   Завершает вызов без значения
1635 Иначе, если act_type in ('OrExclusive', 'OrInclusive')
1636   Цикл — for sublayer, subelement in zip(module.sublayers, act_schema['Elements'].values())
1637     Вызывает schema_write_denorm_to_network(subelement, sublayer, decoder_type)
1639 Иначе
1640   Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2108076"></a>

## freeze_denorm_layers

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_common.py, строка 1642 · function

```
freeze_denorm_layers(module)
```

AST файла · строки 1642–1650

```
1643 Операция — from nne_runtime_basic_cpu_pytorch import Denormalize
1645 Если isinstance(module, Denormalize)
1646   Цикл — for param in module.parameters()
1647     Записывает в param.requires_grad значение False
1648 Иначе
1649   Цикл — for child in module.children()
1650     Вызывает freeze_denorm_layers(child)
```

<a id="sym-2108077"></a>

## train

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_flow_matching.py, строка 22 · function

```
train(config, communicator:AbstractCommunicator, trackers: list[AbstractExperimentTracker] = [])
```

AST · строки 22–275

```
23 Записывает в task_directory значение config['TaskDirectory']
25 Записывает в observation_schema значение config['Schemas']['Observations'][0]['Schema']
26 Записывает в action_schema значение config['Schemas']['Actions'][0]['Schema']
28 Записывает в fm_config значение config['FlowMatchingTrainingSettings']
30 Записывает в act_chunk_size значение int(config['FlowMatchingSettings']['ActionChunkSize'])
32 Записывает в embed_normalization значение config['EmbedNormalizationsInWeights']
34 Записывает в niterations значение int(fm_config['IterationNum'])
35 Записывает в lr значение fm_config['LearningRate']
36 Записывает в weight_decay значение fm_config['WeightDecay']
37 Записывает в batch_size значение int(fm_config['BatchSize'])
39 Записывает в seed значение int(fm_config['Seed'])
41 Записывает в save_snapshots значение fm_config['SaveSnapshots']
42 Записывает в iterations_per_snapshot значение fm_config['IterationsPerSnapshot']
43 Записывает в iterations_per_sync значение 10
45 Если config['Device'] == 'GPU'
46   Если torch.cuda.is_available()
47     Записывает в device значение 'cuda'
48   Иначе
49     Вызывает logger.warning('GPU does not support CUDA. Defaulting to CPU training.')
50     Записывает в device значение 'cpu'
51 Иначе, если config['Device'] == 'CPU'
52   Записывает в device значение 'cpu'
53 Иначе
54   Вызывает logger.warning('Unknown training device "%s". Defaulting to CPU training.' % config['Device'])
55   Записывает в device значение 'cpu'
57 Вызывает np.random.seed(seed)
58 Вызывает torch.manual_seed(seed)
59 Вызывает torch.set_num_threads(1)
61 Записывает в denoiser_network_id значение 0
62 Вызывает logger.info('Receiving Denoiser...')
63 Записывает в denoiser_network значение communicator.get_network(denoiser_network_id)
65 Записывает в encoder_network_id значение 1
66 Вызывает logger.info('Receiving Encoder...')
67 Записывает в encoder_network значение communicator.get_network(encoder_network_id)
69 Записывает в decoder_network_id значение 2
70 Вызывает logger.info('Receiving Decoder...')
71 Записывает в decoder_network значение communicator.get_network(decoder_network_id)
73 Записывает в replay_buffer_id значение 0
74 В контексте — with Profile('Waiting for Experience...')
75   Записывает в response, buffer, _ значение communicator.receive_experience(replay_buffer_id)
77 Вызывает logger.info('Creating Optimizer...')
79 Записывает в optimizer значение torch.optim.AdamW( list(denoiser_network.parameters()) + list(encoder_network.parameters()), lr=lr, amsgrad=True, weight_decay=weight_decay)
86 Записывает в scheduler значение torch.optim.lr_scheduler.LambdaLR(optimizer, lr_lambda = lambda i: 1.0 - float(i) / niterations)
88 Вызывает logger.info('Processing data...')
90 Записывает в observations значение buffer['obs']
91 Записывает в actions значение buffer['act']
93 Вызывает schema_annotate_normalization_observation(observation_schema, observations)
94 Вызывает schema_annotate_normalization_action(action_schema, actions)
96 Если embed_normalization
97   Вызывает schema_write_norm_to_network(observation_schema, encoder_network.model)
98   Вызывает freeze_denorm_layers(decoder_network.model)
100 Если not embed_normalization
101   Записывает в observations значение schema_normalize_observation(observation_schema, observations)
102 Записывает в actions значение schema_normalize_action(action_schema, actions)
105 Вызывает logger.info("=== Normalization Verification ===")
108 Записывает в raycasts значение observations[:, 0:14]
109 Вызывает logger.info(f"RayCasts [0:14] (Manual) - mean: {raycasts.mean():.4f}, std: {raycasts.std():.4f}, min: {raycasts.min():.4f}, max: {raycasts.max():.4f}")
113 Записывает в direction_indices значение [14+i*6+j for i in range(7) for j in range(3)]
114 Записывает в track_directions значение observations[:, direction_indices]
115 Вызывает logger.info(f"Track Directions (Manual) - mean: {track_directions.mean():.4f}, std: {track_directions.std():.4f}")
118 Записывает в location_indices значение [14+i*6+j for i in range(7) for j in range(3, 6)]
119 Записывает в track_locations значение observations[:, location_indices]
120 Вызывает logger.info(f"Track Locations (AutoPerDimension) - mean: {track_locations.mean():.4f}, std: {track_locations.std():.4f}")
121 Вызывает logger.info(f"  Per-dimension mean: {track_locations.mean(axis=0)}")
122 Вызывает logger.info(f"  Per-dimension std: {track_locations.std(axis=0)}")
125 Записывает в velocity значение observations[:, 56:59]
126 Вызывает logger.info(f"Velocity [56:59] (AutoPerDimension) - mean: {velocity.mean():.4f}, std: {velocity.std():.4f}")
127 Вызывает logger.info(f"  Per-dimension mean: {velocity.mean(axis=0)}")
128 Вызывает logger.info(f"  Per-dimension std: {velocity.std(axis=0)}")
131 Вызывает logger.info(f"Actions (AutoPerDimension) - mean: {actions.mean():.4f}, std: {actions.std():.4f}")
132 Вызывает logger.info(f"  Per-dimension mean: {actions.mean(axis=0)}")
133 Вызывает logger.info(f"  Per-dimension std: {actions.std(axis=0)}")
134 Вызывает logger.info("=" * 50)
136 Цикл — for tracker in trackers
137   Вызывает tracker.initialize_tracker()
138   Вызывает tracker.track_dict(config, "config.json")
141 Вызывает logger.info('Begin Training...')
142 Записывает в ti значение 0
143 Записывает в rolling_avg_loss значение None
144 Записывает в max_steps значение len(observations)
146 Цикл с условием — while ti <= niterations
148   Если communicator.has_stop()
149     Записывает в response значение communicator.receive_stop()
150     Операция — assert response == UE_RESPONSE_SUCCESS
151     Выходит из ближайшего цикла или switch — break
154   Цикл — for _ in range(iterations_per_sync)
155     Если ti > niterations
156       Записывает в response значение communicator.send_complete()
157       Операция — assert response == UE_RESPONSE_SUCCESS
158       Выходит из ближайшего цикла или switch — break
160     В контексте — with Profile('Training')
162       Записывает в observations значение torch.as_tensor(observations, dtype=torch.float32, device=device)
163       Записывает в actions значение torch.as_tensor(actions, dtype=torch.float32, device=device)
165       Вызывает optimizer.zero_grad()
167       Записывает в batch_indices значение torch.randint(0, max_steps - act_chunk_size + 1, size=(batch_size,), device=device)
168       Если act_chunk_size > 1
169         Записывает в act_batch_indices значение batch_indices.unsqueeze(1) + torch.arange(act_chunk_size, device=device)
170       Иначе
171         Записывает в act_batch_indices значение batch_indices
175       Записывает в batch_obs значение observations[batch_indices]
176       Записывает в batch_act значение actions[act_batch_indices]
179       Если act_chunk_size > 1
180         Записывает в batch_act значение batch_act.view(batch_size, -1)
182       Записывает в x0 значение torch.randn_like(batch_act)
184       Записывает в t значение torch.rand(batch_size, 1, device=device)
186       Записывает в xt значение (1 - t) * x0 + t * batch_act
187       Записывает в target_velocity значение batch_act - x0
189       Записывает в encoded_obs значение encoder_network(batch_obs)
190       Записывает в denoiser_input значение torch.cat([encoded_obs, xt, t], dim=-1)
193       Записывает в pred_velocity значение denoiser_network(denoiser_input)
195       Записывает в loss значение F.mse_loss(pred_velocity, target_velocity)
197       Вызывает loss.backward()
198       Вызывает optimizer.step()
199       Вызывает scheduler.step()
201     В контексте — with Profile('Logging')
203       Если rolling_avg_loss is None
204         Записывает в rolling_avg_loss значение loss.item()
205       Иначе
206         Записывает в rolling_avg_loss значение rolling_avg_loss * 0.99 + loss.item() * 0.01
208       Вызывает logger.info('\rIter: %7i Loss: %7.5f' % (ti, rolling_avg_loss))
209       Вызывает sys.stdout.flush()
211       Цикл — for tracker in trackers
212         Записывает в tracked_stats значение [ ('loss/loss', loss.item(), ti), ]
215         Вызывает tracker.track(tracked_stats)
218     Если save_snapshots and ti % iterations_per_snapshot == 0
220       Записывает в snapshot_path значение os.path.join(task_directory, "Snapshots")
221       Если not os.path.exists(snapshot_path)
222         Вызывает os.makedirs(snapshot_path)
224       Записывает в denoiser_snapshot значение os.path.join(snapshot_path, 'denoiser' + '.bin')
225       Вызывает save_snapshot_to_file(denoiser_network, denoiser_snapshot)
226       Вызывает logger.info('Saved Denoiser Snapshot to: "%s"' % denoiser_snapshot)
228       Записывает в encoder_snapshot значение os.path.join(snapshot_path, 'encoder' + '.bin')
229       Вызывает save_snapshot_to_file(encoder_network, encoder_snapshot)
230       Вызывает logger.info('Saved Encoder Snapshot to: "%s"' % encoder_snapshot)
233       Если embed_normalization
234         Записывает в original_decoder_state значение copy.deepcopy(decoder_network.model.state_dict())
235         Вызывает schema_write_denorm_to_network(action_schema, decoder_network.model, DecoderType.DIRECT)
237       Записывает в decoder_snapshot значение os.path.join(snapshot_path, 'decoder' + '.bin')
238       Вызывает save_snapshot_to_file(decoder_network, decoder_snapshot)
239       Вызывает logger.info('Saved Decoder Snapshot to: "%s"' % decoder_snapshot)
241       Если embed_normalization
243         Вызывает decoder_network.model.load_state_dict(original_decoder_state)
245       Цикл — for tracker in trackers
246         Записывает в snapshots значение [denoiser_snapshot, encoder_snapshot, decoder_snapshot]
247         Вызывает tracker.track_snapshots(snapshots, str(ti))
249     Обновляет ti операцией += с 1
251   Записывает в networks_version значение ti
255   В контексте — with Profile('Pushing Denoiser...')
256     Записывает в response значение communicator.send_network(0, denoiser_network, networks_version)
257     Операция — assert response == UE_RESPONSE_SUCCESS
259   В контексте — with Profile('Pushing Encoder...')
260     Записывает в response значение communicator.send_network(1, encoder_network, networks_version)
261     Операция — assert response == UE_RESPONSE_SUCCESS
263   В контексте — with Profile('Pushing decoder...')
264     Если embed_normalization
265       Записывает в original_decoder_state значение copy.deepcopy(decoder_network.model.state_dict())
266       Вызывает schema_write_denorm_to_network(action_schema, decoder_network.model, DecoderType.DIRECT)
267     Записывает в response значение communicator.send_network(2, decoder_network, networks_version)
268     Операция — assert response == UE_RESPONSE_SUCCESS
269     Если embed_normalization
270       Вызывает decoder_network.model.load_state_dict(original_decoder_state)
272 Цикл — for tracker in trackers
273   Вызывает tracker.close()
275 Вызывает logger.info("Done!")
```

<a id="sym-2108078"></a>

## train

Plugins/Experimental/LearningCore/Content/Python/learning_core/train_ppo.py, строка 21 · function

```
train(config, communicator:AbstractCommunicator, trackers: list[AbstractExperimentTracker] = [])
```

AST · строки 21–272

```
22 Записывает в task_directory значение config['TaskDirectory']
25 Записывает в observation_schema значение config['Schemas']['Observations'][0]['Schema']
26 Записывает в action_schema значение config['Schemas']['Actions'][0]['Schema']
28 Записывает в ppo_config значение config['PPOSettings']
29 Записывает в niterations значение int(ppo_config['IterationNum'])
30 Записывает в lr_policy значение ppo_config['LearningRatePolicy']
31 Записывает в lr_critic значение ppo_config['LearningRateCritic']
32 Записывает в lr_gamma значение ppo_config['LearningRateDecay']
33 Записывает в weight_decay значение ppo_config['WeightDecay']
34 Записывает в policy_batch_size значение int(ppo_config['PolicyBatchSize'])
35 Записывает в critic_batch_size значение int(ppo_config['CriticBatchSize'])
36 Записывает в policy_window значение int(ppo_config['PolicyWindow'])
37 Записывает в iterations_per_gather значение int(ppo_config['IterationsPerGather'])
38 Записывает в iterations_critic_warmup значение int(ppo_config['CriticWarmupIterations'])
39 Записывает в eps_clip значение ppo_config['EpsilonClip']
40 Записывает в action_surr_weight значение ppo_config['ActionSurrogateWeight']
41 Записывает в action_reg_weight значение ppo_config['ActionRegularizationWeight']
42 Записывает в action_ent_weight значение ppo_config['ActionEntropyWeight']
43 Записывает в return_reg_weight значение ppo_config['ReturnRegularizationWeight']
44 Записывает в gae_lambda значение ppo_config['GaeLambda']
45 Записывает в advantage_normalization значение ppo_config['AdvantageNormalization']
46 Записывает в advantage_min значение ppo_config['AdvantageMin']
47 Записывает в advantage_max значение ppo_config['AdvantageMax']
48 Записывает в use_grad_norm_max_clipping значение ppo_config['UseGradNormMaxClipping']
49 Записывает в grad_norm_max значение ppo_config['GradNormMax']
50 Записывает в trim_episode_start значение int(ppo_config['TrimEpisodeStartStepNum'])
51 Записывает в trim_episode_end значение int(ppo_config['TrimEpisodeEndStepNum'])
52 Записывает в seed значение int(ppo_config['Seed'])
53 Записывает в discount_factor значение ppo_config['DiscountFactor']
54 Записывает в save_snapshots значение ppo_config['SaveSnapshots']
55 Записывает в iterations_per_snapshot значение ppo_config['IterationsPerSnapshot']
57 Вызывает logger.info(json.dumps(config, indent=4))
59 Вызывает np.random.seed(seed)
60 Вызывает torch.manual_seed(seed)
61 Вызывает torch.set_num_threads(1)
64 Записывает в policy_network_id значение 0
65 Вызывает logger.info('Receiving Policy...')
66 Записывает в policy_network значение communicator.get_network(policy_network_id)
69 Записывает в critic_network_id значение 1
70 Вызывает logger.info('Receiving Critic...')
71 Записывает в critic_network значение communicator.get_network(critic_network_id)
74 Записывает в encoder_network_id значение 2
75 Вызывает logger.info('Receiving Encoder...')
76 Записывает в encoder_network значение communicator.get_network(encoder_network_id)
79 Записывает в decoder_network_id значение 3
80 Вызывает logger.info('Receiving Decoder...')
81 Записывает в decoder_network значение communicator.get_network(decoder_network_id)
85 Записывает в optimizer_policy значение torch.optim.AdamW( list(policy_network.parameters()) + list(encoder_network.parameters()) + list(decoder_network.parameters()), lr=lr_policy, amsgrad=True, weight_decay=weight_decay)
93 Записывает в optimizer_critic значение torch.optim.AdamW( list(critic_network.parameters()) + list(encoder_network.parameters()), lr=lr_critic, amsgrad=True, weight_decay=weight_decay)
100 Записывает в scheduler_policy значение torch.optim.lr_scheduler.ExponentialLR(optimizer_policy, gamma=lr_gamma)
101 Записывает в scheduler_critic значение torch.optim.lr_scheduler.ExponentialLR(optimizer_critic, gamma=lr_gamma)
104 Вызывает logger.info('Creating PPO Policy...')
106 Записывает в ppo_trainer значение PPOTrainer( observation_schema, action_schema, policy_network, critic_network, encoder_network, decoder_network, optimizer_policy, optimizer_critic, discount_factor=discount_factor, gae_lambda=gae_lambda, eps_clip=eps_clip, advantage_normalization=advantage_normalization, advantage_min=advantage_min, advantage_max=advantage_max, use_grad_norm_max_clipping=use_grad_norm_max_clipping, grad_norm_max=grad_norm_max, action_surr_weight=action_surr_weight, action_reg_weight=action_reg_weight, action_ent_weight=action_ent_weight, return_reg_weight=return_reg_weight)
128 Цикл — for tracker in trackers
129   Вызывает tracker.initialize_tracker()
132 Вызывает logger.info('Begin Training...')
134 Записывает в ti значение 0
135 Записывает в replay_buffer_id значение 0
137 Цикл с условием — while True: # Pull Experience
140   В контексте — with Profile('Pull Experience')
141     Записывает в response, buffer, exp_stats значение communicator.receive_experience( replay_buffer_id, trim_episode_start, trim_episode_end)
146   Если response == UE_RESPONSE_STOPPED
147     Выходит из ближайшего цикла или switch — break
148   Иначе
149     Операция — assert response == UE_RESPONSE_SUCCESS
150     Записывает в avg_reward значение exp_stats['experience/avg_reward'][0]
151     Записывает в avg_reward_sum значение exp_stats['experience/avg_reward_sum'][0]
152     Записывает в avg_episode_length значение exp_stats['experience/avg_episode_length']
155   Если ti >= niterations
156     Записывает в response значение communicator.send_complete()
157     Операция — assert response == UE_RESPONSE_SUCCESS
158     Выходит из ближайшего цикла или switch — break
162   Записывает в buffer['obs'] значение buffer['obs'][0]
163   Записывает в buffer['obs_next'] значение buffer['obs_next'][0]
164   Записывает в buffer['act'] значение buffer['act'][0]
165   Записывает в buffer['mod'] значение buffer['mod'][0]
166   Записывает в buffer['mem'] значение buffer['mem'][0]
167   Записывает в buffer['mem_next'] значение buffer['mem_next'][0]
168   Записывает в buffer['rew'] значение buffer['rew'][0].squeeze()
171   В контексте — with Profile('Training')
173     Если ti == 0 and iterations_critic_warmup > 0
174       Вызывает ppo_trainer.warmup_critic( buffer=buffer, critic_batch_size=critic_batch_size, recompute_returns_iterations=iterations_critic_warmup, update_func=lambda: communicator.send_ping())
180     Записывает в stats значение ppo_trainer.train( buffer=buffer, policy_batch_size=policy_batch_size, critic_batch_size=critic_batch_size, iterations=iterations_per_gather, policy_window=policy_window, update_func=lambda: communicator.send_ping())
188     Записывает в avg_return значение stats['experience/avg_return']
190   Записывает в networks_version значение ti
192   Вызывает logger.info(f"Setting latest networks in communicator... IDs: [{policy_network_id}, {critic_network_id}, {encoder_network_id}, {decoder_network_id}] | Version: {networks_version}")
193   Вызывает communicator.set_network(policy_network_id, policy_network, networks_version)
194   Вызывает communicator.set_network(critic_network_id, critic_network, networks_version)
195   Вызывает communicator.set_network(encoder_network_id, encoder_network, networks_version)
196   Вызывает communicator.set_network(decoder_network_id, decoder_network, networks_version)
200   В контексте — with Profile('Logging')
202     Вызывает logger.info('\rIter: %7i | Avg Rew: %7.5f | Avg Rew Sum: %7.5f | Avg Return: %7.5f | Avg Episode Len: %7.5f | Batch Size: %d' % (ti, avg_reward, avg_reward_sum, avg_return, avg_episode_length, communicator.get_batch_size()))
204     Вызывает sys.stdout.flush()
206     Цикл — for tracker in trackers
207       Записывает в tracked_stats значение [ ('experience/avg_reward', avg_reward, ti), ('experience/avg_reward_sum', avg_reward_sum, ti), ('experience/avg_return', avg_return, ti), ('experience/avg_episode_length', avg_episode_length, ti) ]
213       Вызывает tracker.track(tracked_stats)
215     Цикл — for bi in range(len(stats['loss/policy']))
217       Цикл — for tracker in trackers
218         Записывает в tracked_stats значение [ ('grads/encoder', stats['grads/encoder'][bi], ti), ('grads/decoder', stats['grads/decoder'][bi], ti), ('grads/policy', stats['grads/policy'][bi], ti), ('grads/critic', stats['grads/critic'][bi], ti), ('loss/critic_ret', stats['loss/critic_ret'][bi], ti), ('loss/critic_reg', stats['loss/critic_reg'][bi], ti), ('loss/critic', stats['loss/critic'][bi], ti), ('loss/policy_surr', stats['loss/policy_surr'][bi], ti), ('loss/policy_reg', stats['loss/policy_reg'][bi], ti), ('loss/policy_ent', stats['loss/policy_ent'][bi], ti), ('loss/policy', stats['loss/policy'][bi], ti) ]
231         Вызывает tracker.track(tracked_stats)
235       Если save_snapshots and ti % iterations_per_snapshot == 0
236         Записывает в save_path значение os.path.join(task_directory, "Snapshots")
238         Если not os.path.exists(save_path)
239           Вызывает os.makedirs(save_path)
241         Записывает в policy_snapshot значение os.path.join(save_path, 'policy' + '.bin')
242         Вызывает save_snapshot_to_file(policy_network, policy_snapshot)
243         Вызывает logger.info('Saved Policy Snapshot to: "%s"' % policy_snapshot)
245         Записывает в critic_snapshot значение os.path.join(save_path, 'critic' + '.bin')
246         Вызывает save_snapshot_to_file(critic_network, critic_snapshot)
247         Вызывает logger.info('Saved Critic Snapshot to: "%s"' % critic_snapshot)
249         Записывает в encoder_snapshot значение os.path.join(save_path, 'encoder' + '.bin')
250         Вызывает save_snapshot_to_file(encoder_network, encoder_snapshot)
251         Вызывает logger.info('Saved Encoder Snapshot to: "%s"' % encoder_snapshot)
253         Записывает в decoder_snapshot значение os.path.join(save_path, 'decoder' + '.bin')
254         Вызывает save_snapshot_to_file(decoder_network, decoder_snapshot)
255         Вызывает logger.info('Saved Decoder Snapshot to: "%s"' % decoder_snapshot)
257         Цикл — for tracker in trackers
258           Записывает в snapshots значение [policy_snapshot, critic_snapshot, encoder_snapshot, decoder_snapshot]
259           Вызывает tracker.track_snapshots(snapshots, str(ti))
261       Обновляет ti операцией += с 1
265       Если ti % 1000 == 0
266         Вызывает scheduler_policy.step()
267         Вызывает scheduler_critic.step()
269 Цикл — for tracker in trackers
270   Вызывает tracker.close()
272 Вызывает logger.info("Done!")
```

<a id="sym-2108079"></a>

## save_config

Plugins/Experimental/LearningCore/Content/Python/train.py, строка 21 · function

```
save_config(config)
```

AST · строки 21–32

```
22 Записывает в config_dir значение os.path.join(config['TaskDirectory'], 'Configs')
23 Если not os.path.exists(config_dir)
24   Вызывает os.makedirs(config_dir)
26 В контексте — with open(os.path.join(config_dir, '%s_%s_%s_%s.json' % ( config['TaskName'], config['TrainerMethod'], config['CommunicationType'], config['TimeStamp'])), 'w') as f
32   Вызывает json.dump(config, f, indent=4)
```

<a id="sym-2108080"></a>

## compress_weights

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 103 · function

```
compress_weights(weights, eps=1e-8)
```

AST · строки 103–121

```
105 Если weights.shape[-1] > 0
106   Записывает в maxs значение weights.max(axis=-1)
107   Записывает в mins значение weights.min(axis=-1)
108   Записывает в ranges значение np.maximum(maxs - mins, eps)
110   Записывает в compressed значение np.round( 65535.0 * np.clip((weights - mins[..., None]) / ranges[..., None], 0.0, 1.0) ).astype(np.uint16)
113   Записывает в offsets значение mins
114   Записывает в scales значение ranges / 65535.0
116   Возвращает compressed, offsets, scales
117 Иначе
118   Записывает в compressed значение np.zeros_like(weights, dtype=np.uint16)
119   Записывает в offsets значение np.zeros([weights.shape[0]], dtype=np.float32)
120   Записывает в scales значение np.ones([weights.shape[0]], dtype=np.float32)
121   Возвращает compressed, offsets, scales
```

<a id="sym-2108081"></a>

## decompress_weights

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 124 · function

```
decompress_weights(compressed, offsets, scales)
```

AST · строки 124–125

```
125 Возвращает compressed.astype(np.float32) * scales[..., None] + offsets[..., None]
```

<a id="sym-2108082"></a>

## serialization_align

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 131 · function

```
serialization_align(offset, alignment)
```

AST · строки 131–132

```
132 Возвращает ((offset + alignment - 1) // alignment) * alignment
```

<a id="sym-2108083"></a>

## serialization_size_uint32

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 138 · function

```
serialization_size_uint32(offset)
```

AST · строки 138–139

```
139 Возвращает serialization_align(offset, 4) + 4
```

<a id="sym-2108084"></a>

## serialization_size_float

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 142 · function

```
serialization_size_float(offset)
```

AST · строки 142–143

```
143 Возвращает serialization_align(offset, 4) + 4
```

<a id="sym-2108085"></a>

## serialization_size_float_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 146 · function

```
serialization_size_float_array(offset, x)
```

AST · строки 146–147

```
147 Возвращает serialization_align(offset, 64) + (np.prod(x.shape) * 4)
```

<a id="sym-2108086"></a>

## serialization_size_uint16_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 150 · function

```
serialization_size_uint16_array(offset, x)
```

AST · строки 150–151

```
151 Возвращает serialization_align(offset, 64) + (np.prod(x.shape) * 2)
```

<a id="sym-2108087"></a>

## serialization_size_uint32_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 154 · function

```
serialization_size_uint32_array(offset, x)
```

AST · строки 154–155

```
155 Возвращает serialization_align(offset, 64) + (np.prod(x.shape) * 4)
```

<a id="sym-2108088"></a>

## serialization_size_cstr

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 158 · function

```
serialization_size_cstr(offset, x)
```

AST · строки 158–159

```
159 Возвращает serialization_size_uint32(offset) + len(bytes(x)) + 1
```

<a id="sym-2108089"></a>

## serialization_size_layer

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 162 · function

```
serialization_size_layer(offset, layer)
```

AST · строки 162–352

```
164 Записывает в layer_type значение layer["Type"]
165 Записывает в offset значение serialization_size_uint32(offset)
167 Если layer_type == "Invalid"
168   Выбрасывает исключение — raise Exception("Invalid Layer")
170 Иначе, если layer_type == "Sequence"
171   Записывает в offset значение serialization_size_uint32(offset)
172   Записывает в offset значение serialization_size_layer_list(offset, layer["Layers"])
174 Иначе, если layer_type in ["Normalize", "Denormalize"]
175   Записывает в offset значение serialization_size_uint32(offset)
176   Записывает в offset значение serialization_size_float_array(offset, layer["Mean"])
177   Записывает в offset значение serialization_size_float_array(offset, layer["Std"])
179 Иначе, если layer_type == "Linear"
180   Записывает в offset значение serialization_size_uint32(offset)
181   Записывает в offset значение serialization_size_uint32(offset)
182   Записывает в offset значение serialization_size_float_array(offset, layer["Biases"])
183   Записывает в offset значение serialization_size_float_array(offset, layer["Weights"])
185 Иначе, если layer_type == "CompressedLinear"
186   Записывает в offset значение serialization_size_uint32(offset)
187   Записывает в offset значение serialization_size_uint32(offset)
188   Записывает в offset значение serialization_size_float_array(offset, layer["WeightOffsets"])
189   Записывает в offset значение serialization_size_float_array(offset, layer["WeightScales"])
190   Записывает в offset значение serialization_size_float_array(offset, layer["Biases"])
191   Записывает в offset значение serialization_size_uint16_array(offset, layer["Weights"])
193 Иначе, если layer_type == "MultiLinear"
194   Записывает в offset значение serialization_size_uint32(offset)
195   Записывает в offset значение serialization_size_uint32(offset)
196   Записывает в offset значение serialization_size_uint32(offset)
197   Записывает в offset значение serialization_size_float_array(offset, layer["Biases"])
198   Записывает в offset значение serialization_size_float_array(offset, layer["Weights"])
200 Иначе, если layer_type in ["ReLU", "ELU", "TanH", "GELU", "Softmax"]
201   Записывает в offset значение serialization_size_uint32(offset)
203 Иначе, если layer_type == "PReLU"
204   Записывает в offset значение serialization_size_uint32(offset)
205   Записывает в offset значение serialization_size_float_array(offset, layer["Alpha"])
207 Иначе, если layer_type == "MemoryCell"
208   Записывает в offset значение serialization_size_uint32(offset)
209   Записывает в offset значение serialization_size_uint32(offset)
210   Записывает в offset значение serialization_size_uint32(offset)
211   Записывает в offset значение serialization_size_layer(offset, layer["RememberLayer"])
212   Записывает в offset значение serialization_size_layer(offset, layer["PassthroughLayer"])
213   Записывает в offset значение serialization_size_layer(offset, layer["MemoryUpdateLayer"])
214   Записывает в offset значение serialization_size_layer(offset, layer["OutputInputUpdateLayer"])
215   Записывает в offset значение serialization_size_layer(offset, layer["OutputMemoryUpdateLayer"])
217 Иначе, если layer_type == "Copy"
218   Записывает в offset значение serialization_size_uint32(offset)
220 Иначе, если layer_type == "Concat"
221   Записывает в offset значение serialization_size_uint32(offset)
222   Записывает в offset значение serialization_size_uint32_array(offset, layer["InputSizes"])
223   Записывает в offset значение serialization_size_uint32_array(offset, layer["OutputSizes"])
224   Записывает в offset значение serialization_size_layer_list(offset, layer["Layers"])
226 Иначе, если layer_type == "Array"
227   Записывает в offset значение serialization_size_uint32(offset)
228   Записывает в offset значение serialization_size_uint32(offset)
229   Записывает в offset значение serialization_size_uint32(offset)
230   Записывает в offset значение serialization_size_layer(offset, layer["SubLayer"])
232 Иначе, если layer_type == "AggregateSet"
233   Записывает в offset значение serialization_size_uint32(offset)
234   Записывает в offset значение serialization_size_uint32(offset)
235   Записывает в offset значение serialization_size_uint32(offset)
236   Записывает в offset значение serialization_size_uint32(offset)
237   Записывает в offset значение serialization_size_uint32(offset)
238   Записывает в offset значение serialization_size_uint32(offset)
239   Записывает в offset значение serialization_size_layer(offset, layer["SubLayer"])
240   Записывает в offset значение serialization_size_layer(offset, layer["QueryLayer"])
241   Записывает в offset значение serialization_size_layer(offset, layer["KeyLayer"])
242   Записывает в offset значение serialization_size_layer(offset, layer["ValueLayer"])
244 Иначе, если layer_type == "AggregateOrExclusive"
245   Записывает в offset значение serialization_size_uint32(offset)
246   Записывает в offset значение serialization_size_uint32(offset)
247   Записывает в offset значение serialization_size_uint32_array(offset, layer["SubLayerInputSizes"])
248   Записывает в offset значение serialization_size_uint32_array(offset, layer["SubLayerOutputSizes"])
249   Записывает в offset значение serialization_size_layer_list(offset, layer["SubLayers"])
250   Записывает в offset значение serialization_size_layer_list(offset, layer["Encoders"])
252 Иначе, если layer_type == "AggregateOrInclusive"
253   Записывает в offset значение serialization_size_uint32(offset)
254   Записывает в offset значение serialization_size_uint32(offset)
255   Записывает в offset значение serialization_size_uint32(offset)
256   Записывает в offset значение serialization_size_uint32(offset)
257   Записывает в offset значение serialization_size_uint32_array(offset, layer["SubLayerInputSizes"])
258   Записывает в offset значение serialization_size_uint32_array(offset, layer["SubLayerOutputSizes"])
259   Записывает в offset значение serialization_size_layer_list(offset, layer["SubLayers"])
260   Записывает в offset значение serialization_size_layer_list(offset, layer["QueryLayers"])
261   Записывает в offset значение serialization_size_layer_list(offset, layer["KeyLayers"])
262   Записывает в offset значение serialization_size_layer_list(offset, layer["ValueLayers"])
264 Иначе, если layer_type == "Clamp"
265   Записывает в offset значение serialization_size_uint32(offset)
266   Записывает в offset значение serialization_size_float_array(offset, layer["MinValues"])
267   Записывает в offset значение serialization_size_float_array(offset, layer["MaxValues"])
269 Иначе, если layer_type == "SparseMixtureOfExperts"
270   Записывает в offset значение serialization_size_uint32(offset)
271   Записывает в offset значение serialization_size_uint32(offset)
272   Записывает в offset значение serialization_size_layer(offset, layer["GatingLayer"])
273   Записывает в offset значение serialization_size_uint32(offset)
274   Записывает в offset значение serialization_size_layer_list(offset, layer["SubLayers"])
276 Иначе, если layer_type == "LayerNorm"
277   Записывает в offset значение serialization_size_uint32(offset)
278   Записывает в offset значение serialization_size_float_array(offset, layer["Offset"])
279   Записывает в offset значение serialization_size_float_array(offset, layer["Scale"])
280   Записывает в offset значение serialization_size_float(offset)
282 Иначе, если layer_type == "LipschiztLinear"
283   Записывает в offset значение serialization_size_uint32(offset)
284   Записывает в offset значение serialization_size_uint32(offset)
285   Записывает в offset значение serialization_size_float_array(offset, layer["Biases"])
286   Записывает в offset значение serialization_size_float_array(offset, layer["Weights"])
288 Иначе, если layer_type == "Tile"
289   Записывает в offset значение serialization_size_uint32(offset)
290   Записывает в offset значение serialization_size_uint32(offset)
292 Иначе, если layer_type == "Spread"
293   Записывает в offset значение serialization_size_uint32(offset)
294   Записывает в offset значение serialization_size_uint32(offset)
295   Записывает в offset значение serialization_size_uint32_array(offset, layer["OutputSizes"])
296   Записывает в offset значение serialization_size_layer_list(offset, layer["Layers"])
298 Иначе, если layer_type == "Slice"
299   Записывает в offset значение serialization_size_uint32(offset)
300   Записывает в offset значение serialization_size_uint32(offset)
301   Записывает в offset значение serialization_size_uint32(offset)
303 Иначе, если layer_type == "Residual"
304   Записывает в offset значение serialization_size_uint32(offset)
305   Записывает в offset значение serialization_size_layer(offset, layer["SubLayer"])
307 Иначе, если layer_type == "FiLM"
308   Записывает в offset значение serialization_size_uint32(offset)
309   Записывает в offset значение serialization_size_uint32(offset)
310   Записывает в offset значение serialization_size_uint32(offset)
311   Записывает в offset значение serialization_size_uint32(offset)
312   Записывает в offset значение serialization_size_uint32(offset)
313   Записывает в offset значение serialization_size_uint32(offset)
314   Записывает в offset значение serialization_size_layer(offset, layer["PrefixLayer"])
315   Записывает в offset значение serialization_size_layer(offset, layer["ConditionLayer"])
316   Записывает в offset значение serialization_size_layer(offset, layer["PostfixLayer"])
318 Иначе, если layer_type == "GRUCell"
319   Записывает в offset значение serialization_size_uint32(offset)
320   Записывает в offset значение serialization_size_uint32(offset)
321   Записывает в offset значение serialization_size_layer(offset, layer["RememberLayer"])
322   Записывает в offset значение serialization_size_layer(offset, layer["UpdateLayer"])
323   Записывает в offset значение serialization_size_layer(offset, layer["ActivationLayer"])
325 Иначе, если layer_type == "Conv1d"
326   Записывает в offset значение serialization_size_uint32(offset)
327   Записывает в offset значение serialization_size_uint32(offset)
328   Записывает в offset значение serialization_size_uint32(offset)
329   Записывает в offset значение serialization_size_uint32(offset)
330   Записывает в offset значение serialization_size_uint32(offset)
331   Записывает в offset значение serialization_size_uint32(offset)
332   Записывает в offset значение serialization_size_float_array(offset, layer["Weights"])
333   Записывает в offset значение serialization_size_float_array(offset, layer["Biases"])
334   Записывает в offset значение serialization_size_layer(offset, layer["SubLayer"])
336 Иначе, если layer_type == "Conv2d"
337   Записывает в offset значение serialization_size_uint32(offset)
338   Записывает в offset значение serialization_size_uint32(offset)
339   Записывает в offset значение serialization_size_uint32(offset)
340   Записывает в offset значение serialization_size_uint32(offset)
341   Записывает в offset значение serialization_size_uint32(offset)
342   Записывает в offset значение serialization_size_uint32(offset)
343   Записывает в offset значение serialization_size_uint32(offset)
344   Записывает в offset значение serialization_size_uint32(offset)
345   Записывает в offset значение serialization_size_float_array(offset, layer["Weights"])
346   Записывает в offset значение serialization_size_float_array(offset, layer["Biases"])
347   Записывает в offset значение serialization_size_layer(offset, layer["SubLayer"])
349 Иначе
350   Выбрасывает исключение — raise Exception('Unknown Layer Type "%s"' % layer_type)
352 Возвращает offset
```

<a id="sym-2108090"></a>

## serialization_size_layer_list

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 355 · function

```
serialization_size_layer_list(offset, layers)
```

AST · строки 355–358

```
356 Цикл — for layer in layers
357   Записывает в offset значение serialization_size_layer(offset, layer)
358 Возвращает offset
```

<a id="sym-2108091"></a>

## serialization_size_model

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 361 · function

```
serialization_size_model(offset, layer)
```

AST · строки 361–368

```
363 Операция — assert offset % 64 == 0
364 Записывает в offset значение serialization_size_uint32(offset)
365 Записывает в offset значение serialization_size_uint32(offset)
366 Записывает в offset значение serialization_size_layer(offset, layer)
368 Возвращает offset
```

<a id="sym-2108092"></a>

## serialization_save_uint32

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 374 · function

```
serialization_save_uint32(offset, x, buffer)
```

AST · строки 374–377

```
375 Записывает в offset значение serialization_align(offset, 4)
376 Записывает в buffer[offset : offset + 4] значение np.frombuffer(struct.pack("I", x), np.uint8)
377 Возвращает offset + 4
```

<a id="sym-2108093"></a>

## serialization_save_float

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 380 · function

```
serialization_save_float(offset, x, buffer)
```

AST · строки 380–383

```
381 Записывает в offset значение serialization_align(offset, 4)
382 Записывает в buffer[offset : offset + 4] значение np.frombuffer(struct.pack("f", x), np.uint8)
383 Возвращает offset + 4
```

<a id="sym-2108094"></a>

## serialization_save_float_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 386 · function

```
serialization_save_float_array(offset, x, buffer)
```

AST · строки 386–390

```
387 Записывает в offset значение serialization_align(offset, 64)
388 Записывает в data значение np.frombuffer(np.asarray(x, dtype=np.float32).tobytes(), np.uint8)
389 Записывает в buffer[offset : offset + len(data)] значение data
390 Возвращает offset + len(data)
```

<a id="sym-2108095"></a>

## serialization_save_uint16_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 393 · function

```
serialization_save_uint16_array(offset, x, buffer)
```

AST · строки 393–397

```
394 Записывает в offset значение serialization_align(offset, 64)
395 Записывает в data значение np.frombuffer(np.asarray(x, dtype=np.uint16).tobytes(), np.uint8)
396 Записывает в buffer[offset : offset + len(data)] значение data
397 Возвращает offset + len(data)
```

<a id="sym-2108096"></a>

## serialization_save_uint32_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 400 · function

```
serialization_save_uint32_array(offset, x, buffer)
```

AST · строки 400–404

```
401 Записывает в offset значение serialization_align(offset, 64)
402 Записывает в data значение np.frombuffer(np.asarray(x, dtype=np.uint32).tobytes(), np.uint8)
403 Записывает в buffer[offset : offset + len(data)] значение data
404 Возвращает offset + len(data)
```

<a id="sym-2108097"></a>

## serialization_save_cstr

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 407 · function

```
serialization_save_cstr(offset, x, buffer)
```

AST · строки 407–411

```
408 Записывает в offset значение serialization_save_uint32(offset, len(bytes(x)) + 1, buffer)
409 Записывает в data значение np.hstack([np.frombuffer(bytes(x), np.uint8), 0])
410 Записывает в buffer[offset : offset + len(data)] значение data
411 Возвращает offset + len(data)
```

<a id="sym-2108098"></a>

## serialization_save_layer

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 414 · function

```
serialization_save_layer(offset, layer, buffer)
```

AST · строки 414–609

```
416 Записывает в layer_type значение layer["Type"]
417 Записывает в offset значение serialization_save_uint32(offset, layer_id_map[layer_type], buffer)
419 Если layer_type == "Invalid"
420   Выбрасывает исключение — raise Exception("Invalid Layer")
422 Иначе, если layer_type == "Sequence"
423   Записывает в offset значение serialization_save_uint32(offset, len(layer["Layers"]), buffer)
424   Записывает в offset значение serialization_save_layer_list(offset, layer["Layers"], buffer)
426 Иначе, если layer_type == "Normalize"
427   Записывает в offset значение serialization_save_uint32(offset, layer["Mean"].shape[0], buffer)
428   Записывает в offset значение serialization_save_float_array(offset, layer["Mean"], buffer)
429   Записывает в offset значение serialization_save_float_array(offset, layer["Std"], buffer)
431 Иначе, если layer_type == "Denormalize"
432   Записывает в offset значение serialization_save_uint32(offset, layer["Mean"].shape[0], buffer)
433   Записывает в offset значение serialization_save_float_array(offset, layer["Mean"], buffer)
434   Записывает в offset значение serialization_save_float_array(offset, layer["Std"], buffer)
436 Иначе, если layer_type == "Linear"
437   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[0], buffer)
438   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[1], buffer)
439   Записывает в offset значение serialization_save_float_array(offset, layer["Biases"], buffer)
440   Записывает в offset значение serialization_save_float_array(offset, layer["Weights"], buffer)
442 Иначе, если layer_type == "CompressedLinear"
443   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[0], buffer)
444   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[1], buffer)
445   Записывает в offset значение serialization_save_float_array(offset, layer["WeightOffsets"], buffer)
446   Записывает в offset значение serialization_save_float_array(offset, layer["WeightScales"], buffer)
447   Записывает в offset значение serialization_save_float_array(offset, layer["Biases"], buffer)
448   Записывает в offset значение serialization_save_uint16_array(offset, layer["Weights"], buffer)
450 Иначе, если layer_type == "MultiLinear"
451   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[0], buffer)
452   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[1], buffer)
453   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[2], buffer)
454   Записывает в offset значение serialization_save_float_array(offset, layer["Biases"], buffer)
455   Записывает в offset значение serialization_save_float_array(offset, layer["Weights"], buffer)
457 Иначе, если layer_type in ["ReLU", "ELU", "TanH", "GELU", "Softmax"]
458   Записывает в offset значение serialization_save_uint32(offset, layer["Size"], buffer)
460 Иначе, если layer_type == "PReLU"
461   Записывает в offset значение serialization_save_uint32(offset, layer["Alpha"].shape[0], buffer)
462   Записывает в offset значение serialization_save_float_array(offset, layer["Alpha"], buffer)
464 Иначе, если layer_type == "MemoryCell"
465   Записывает в offset значение serialization_save_uint32(offset, layer["InputSize"], buffer)
466   Записывает в offset значение serialization_save_uint32(offset, layer["OutputSize"], buffer)
467   Записывает в offset значение serialization_save_uint32(offset, layer["MemorySize"], buffer)
468   Записывает в offset значение serialization_save_layer(offset, layer["RememberLayer"], buffer)
469   Записывает в offset значение serialization_save_layer(offset, layer["PassthroughLayer"], buffer)
470   Записывает в offset значение serialization_save_layer(offset, layer["MemoryUpdateLayer"], buffer)
471   Записывает в offset значение serialization_save_layer(offset, layer["OutputInputUpdateLayer"], buffer)
472   Записывает в offset значение serialization_save_layer(offset, layer["OutputMemoryUpdateLayer"], buffer)
474 Иначе, если layer_type == "Copy"
475   Записывает в offset значение serialization_save_uint32(offset, layer["Size"], buffer)
477 Иначе, если layer_type == "Concat"
478   Записывает в offset значение serialization_save_uint32(offset, len(layer["Layers"]), buffer)
479   Записывает в offset значение serialization_save_uint32_array(offset, layer["InputSizes"], buffer)
480   Записывает в offset значение serialization_save_uint32_array(offset, layer["OutputSizes"], buffer)
481   Записывает в offset значение serialization_save_layer_list(offset, layer["Layers"], buffer)
483 Иначе, если layer_type == "Array"
484   Записывает в offset значение serialization_save_uint32(offset, layer["ElementNum"], buffer)
485   Записывает в offset значение serialization_save_uint32(offset, layer["ElementInputSize"], buffer)
486   Записывает в offset значение serialization_save_uint32(offset, layer["ElementOutputSize"], buffer)
487   Записывает в offset значение serialization_save_layer(offset, layer["SubLayer"], buffer)
489 Иначе, если layer_type == "AggregateSet"
490   Записывает в offset значение serialization_save_uint32(offset, layer["MaxElementNum"], buffer)
491   Записывает в offset значение serialization_save_uint32(offset, layer["ElementInputSize"], buffer)
492   Записывает в offset значение serialization_save_uint32(offset, layer["ElementOutputSize"], buffer)
493   Записывает в offset значение serialization_save_uint32(offset, layer["OutputEncodingSize"], buffer)
494   Записывает в offset значение serialization_save_uint32(offset, layer["AttentionEncodingSize"], buffer)
495   Записывает в offset значение serialization_save_uint32(offset, layer["AttentionHeadNum"], buffer)
496   Записывает в offset значение serialization_save_layer(offset, layer["SubLayer"], buffer)
497   Записывает в offset значение serialization_save_layer(offset, layer["QueryLayer"], buffer)
498   Записывает в offset значение serialization_save_layer(offset, layer["KeyLayer"], buffer)
499   Записывает в offset значение serialization_save_layer(offset, layer["ValueLayer"], buffer)
501 Иначе, если layer_type == "AggregateOrExclusive"
502   Записывает в offset значение serialization_save_uint32(offset, len(layer["SubLayers"]), buffer)
503   Записывает в offset значение serialization_save_uint32(offset, layer["OutputEncodingSize"], buffer)
504   Записывает в offset значение serialization_save_uint32_array(offset, layer["SubLayerInputSizes"], buffer)
505   Записывает в offset значение serialization_save_uint32_array(offset, layer["SubLayerOutputSizes"], buffer)
506   Записывает в offset значение serialization_save_layer_list(offset, layer["SubLayers"], buffer)
507   Записывает в offset значение serialization_save_layer_list(offset, layer["Encoders"], buffer)
509 Иначе, если layer_type == "AggregateOrInclusive"
510   Записывает в offset значение serialization_save_uint32(offset, len(layer["SubLayers"]), buffer)
511   Записывает в offset значение serialization_save_uint32(offset, layer["OutputEncodingSize"], buffer)
512   Записывает в offset значение serialization_save_uint32(offset, layer["AttentionEncodingSize"], buffer)
513   Записывает в offset значение serialization_save_uint32(offset, layer["AttentionHeadNum"], buffer)
514   Записывает в offset значение serialization_save_uint32_array(offset, layer["SubLayerInputSizes"], buffer)
515   Записывает в offset значение serialization_save_uint32_array(offset, layer["SubLayerOutputSizes"], buffer)
516   Записывает в offset значение serialization_save_layer_list(offset, layer["SubLayers"], buffer)
517   Записывает в offset значение serialization_save_layer_list(offset, layer["QueryLayers"], buffer)
518   Записывает в offset значение serialization_save_layer_list(offset, layer["KeyLayers"], buffer)
519   Записывает в offset значение serialization_save_layer_list(offset, layer["ValueLayers"], buffer)
521 Иначе, если layer_type == "Clamp"
522   Записывает в offset значение serialization_save_uint32(offset, layer["MinValues"].shape[0], buffer)
523   Записывает в offset значение serialization_save_float_array(offset, layer["MinValues"], buffer)
524   Записывает в offset значение serialization_save_float_array(offset, layer["MaxValues"], buffer)
526 Иначе, если layer_type == "SparseMixtureOfExperts"
527   Записывает в offset значение serialization_save_uint32(offset, layer["InputSize"], buffer)
528   Записывает в offset значение serialization_save_uint32(offset, layer["OutputSize"], buffer)
529   Записывает в offset значение serialization_save_layer(offset, layer["GatingLayer"], buffer)
530   Записывает в offset значение serialization_save_uint32(offset, len(layer["SubLayers"]), buffer)
531   Записывает в offset значение serialization_save_layer_list(offset, layer["SubLayers"], buffer)
533 Иначе, если layer_type == "LayerNorm"
534   Записывает в offset значение serialization_save_uint32(offset, layer["Offset"].shape[0], buffer)
535   Записывает в offset значение serialization_save_float_array(offset, layer["Offset"], buffer)
536   Записывает в offset значение serialization_save_float_array(offset, layer["Scale"], buffer)
537   Записывает в offset значение serialization_save_float(offset, layer["Epsilon"], buffer)
539 Иначе, если layer_type == "LipschiztLinear"
540   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[0], buffer)
541   Записывает в offset значение serialization_save_uint32(offset, layer["Weights"].shape[1], buffer)
542   Записывает в offset значение serialization_save_float_array(offset, layer["Biases"], buffer)
543   Записывает в offset значение serialization_save_float_array(offset, layer["Weights"], buffer)
545 Иначе, если layer_type == "Tile"
546   Записывает в offset значение serialization_save_uint32(offset, layer["InputSize"], buffer)
547   Записывает в offset значение serialization_save_uint32(offset, layer["Repeats"], buffer)
549 Иначе, если layer_type == "Spread"
550   Записывает в offset значение serialization_save_uint32(offset, len(layer["Layers"]), buffer)
551   Записывает в offset значение serialization_save_uint32(offset, layer["InputSize"], buffer)
552   Записывает в offset значение serialization_save_uint32_array(offset, layer["OutputSizes"], buffer)
553   Записывает в offset значение serialization_save_layer_list(offset, layer["Layers"], buffer)
555 Иначе, если layer_type == "Slice"
556   Записывает в offset значение serialization_save_uint32(offset, layer["InputSize"], buffer)
557   Записывает в offset значение serialization_save_uint32(offset, layer["SliceOffset"], buffer)
558   Записывает в offset значение serialization_save_uint32(offset, layer["SliceSize"], buffer)
560 Иначе, если layer_type == "Residual"
561   Записывает в offset значение serialization_save_uint32(offset, layer["InputOutputSize"], buffer)
562   Записывает в offset значение serialization_save_layer(offset, layer["SubLayer"], buffer)
564 Иначе, если layer_type == "FiLM"
565   Записывает в offset значение serialization_save_uint32(offset, layer["PrefixInputSize"], buffer)
566   Записывает в offset значение serialization_save_uint32(offset, layer["PrefixOutputSize"], buffer)
567   Записывает в offset значение serialization_save_uint32(offset, layer["ConditionInputSize"], buffer)
568   Записывает в offset значение serialization_save_uint32(offset, layer["ConditionOutputSize"], buffer)
569   Записывает в offset значение serialization_save_uint32(offset, layer["PostfixInputSize"], buffer)
570   Записывает в offset значение serialization_save_uint32(offset, layer["PostfixOutputSize"], buffer)
571   Записывает в offset значение serialization_save_layer(offset, layer["PrefixLayer"], buffer)
572   Записывает в offset значение serialization_save_layer(offset, layer["ConditionLayer"], buffer)
573   Записывает в offset значение serialization_save_layer(offset, layer["PostfixLayer"], buffer)
575 Иначе, если layer_type == "GRUCell"
576   Записывает в offset значение serialization_save_uint32(offset, layer["InputSize"], buffer)
577   Записывает в offset значение serialization_save_uint32(offset, layer["OutputSize"], buffer)
578   Записывает в offset значение serialization_save_layer(offset, layer["RememberLayer"], buffer)
579   Записывает в offset значение serialization_save_layer(offset, layer["UpdateLayer"], buffer)
580   Записывает в offset значение serialization_save_layer(offset, layer["ActivationLayer"], buffer)
582 Иначе, если layer_type == "Conv1d"
583   Записывает в offset значение serialization_save_uint32(offset, layer["InputLength"], buffer)
584   Записывает в offset значение serialization_save_uint32(offset, layer["InChannels"], buffer)
585   Записывает в offset значение serialization_save_uint32(offset, layer["OutChannels"], buffer)
586   Записывает в offset значение serialization_save_uint32(offset, layer["KernelSize"], buffer)
587   Записывает в offset значение serialization_save_uint32(offset, layer["Padding"], buffer)
588   Записывает в offset значение serialization_save_uint32(offset, layer["PaddingMode"], buffer)
589   Записывает в offset значение serialization_save_float_array(offset, layer["Weights"], buffer)
590   Записывает в offset значение serialization_save_float_array(offset, layer["Biases"], buffer)
591   Записывает в offset значение serialization_save_layer(offset, layer["SubLayer"], buffer)
593 Иначе, если layer_type == "Conv2d"
594   Записывает в offset значение serialization_save_uint32(offset, layer["InputHeight"], buffer)
595   Записывает в offset значение serialization_save_uint32(offset, layer["InputWidth"], buffer)
596   Записывает в offset значение serialization_save_uint32(offset, layer["InChannels"], buffer)
597   Записывает в offset значение serialization_save_uint32(offset, layer["OutChannels"], buffer)
598   Записывает в offset значение serialization_save_uint32(offset, layer["KernelSize"], buffer)
599   Записывает в offset значение serialization_save_uint32(offset, layer["Stride"], buffer)
600   Записывает в offset значение serialization_save_uint32(offset, layer["Padding"], buffer)
601   Записывает в offset значение serialization_save_uint32(offset, layer["PaddingMode"], buffer)
602   Записывает в offset значение serialization_save_float_array(offset, layer["Weights"], buffer)
603   Записывает в offset значение serialization_save_float_array(offset, layer["Biases"], buffer)
604   Записывает в offset значение serialization_save_layer(offset, layer["SubLayer"], buffer)
606 Иначе
607   Выбрасывает исключение — raise Exception('Unknown Layer Type "%s"' % layer_type)
609 Возвращает offset
```

<a id="sym-2108099"></a>

## serialization_save_layer_list

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 612 · function

```
serialization_save_layer_list(offset, layers, buffer)
```

AST · строки 612–615

```
613 Цикл — for layer in layers
614   Записывает в offset значение serialization_save_layer(offset, layer, buffer)
615 Возвращает offset
```

<a id="sym-2108100"></a>

## serialization_save_model

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 619 · function

```
serialization_save_model(offset, layer, buffer)
```

AST · строки 619–626

```
621 Операция — assert offset % 64 == 0
622 Записывает в offset значение serialization_save_uint32(offset, magic_number, buffer)
623 Записывает в offset значение serialization_save_uint32(offset, version_number, buffer)
624 Записывает в offset значение serialization_save_layer(offset, layer, buffer)
626 Возвращает offset
```

<a id="sym-2108101"></a>

## serialization_save_model_to_file

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 629 · function

```
serialization_save_model_to_file(f, layer)
```

AST · строки 629–633

```
630 Записывает в buffer значение np.zeros([serialization_size_model(0, layer)], dtype=np.uint8)
631 Записывает в offset значение serialization_save_model(0, layer, buffer)
632 Операция — assert offset == len(buffer)
633 Вызывает f.write(buffer.tobytes())
```

<a id="sym-2108102"></a>

## serialization_load_uint32

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 639 · function

```
serialization_load_uint32(offset, buffer)
```

AST · строки 639–642

```
640 Записывает в offset значение serialization_align(offset, 4)
641 Записывает в data значение struct.unpack("I", buffer[offset : offset + 4].tobytes())[0]
642 Возвращает offset + 4, data
```

<a id="sym-2108103"></a>

## serialization_load_float

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 645 · function

```
serialization_load_float(offset, buffer)
```

AST · строки 645–648

```
646 Записывает в offset значение serialization_align(offset, 4)
647 Записывает в data значение struct.unpack("f", buffer[offset : offset + 4].tobytes())[0]
648 Возвращает offset + 4, data
```

<a id="sym-2108104"></a>

## serialization_load_float_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 651 · function

```
serialization_load_float_array(offset, buffer, shape)
```

AST · строки 651–660

```
652 Записывает в offset значение serialization_align(offset, 64)
653 Записывает в data значение ( np.frombuffer( buffer[offset : offset + np.prod(shape) * 4].tobytes(), dtype=np.float32 ) .reshape(shape) .copy() )
660 Возвращает offset + np.prod(shape) * 4, data
```

<a id="sym-2108105"></a>

## serialization_load_uint16_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 663 · function

```
serialization_load_uint16_array(offset, buffer, shape)
```

AST · строки 663–672

```
664 Записывает в offset значение serialization_align(offset, 64)
665 Записывает в data значение ( np.frombuffer( buffer[offset : offset + np.prod(shape) * 2].tobytes(), dtype=np.uint16 ) .reshape(shape) .copy() )
672 Возвращает offset + np.prod(shape) * 2, data
```

<a id="sym-2108106"></a>

## serialization_load_uint32_array

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 675 · function

```
serialization_load_uint32_array(offset, buffer, shape)
```

AST · строки 675–684

```
676 Записывает в offset значение serialization_align(offset, 64)
677 Записывает в data значение ( np.frombuffer( buffer[offset : offset + np.prod(shape) * 4].tobytes(), dtype=np.uint32 ) .reshape(shape) .copy() )
684 Возвращает offset + np.prod(shape) * 4, data
```

<a id="sym-2108107"></a>

## serialization_load_layer

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 687 · function

```
serialization_load_layer(offset, buffer)
```

AST · строки 687–1020

```
689 Записывает в offset, layer_type_id значение serialization_load_uint32(offset, buffer)
691 Записывает в layer_type значение layer_id_map_inv[layer_type_id]
693 Если layer_type == "Invalid"
694   Выбрасывает исключение — raise Exception("Invalid Layer")
696 Иначе, если layer_type == "Sequence"
697   Записывает в offset, layer_num значение serialization_load_uint32(offset, buffer)
698   Записывает в layers значение []
699   Цикл — for i in range(layer_num)
700     Записывает в offset, l значение serialization_load_layer(offset, buffer)
701     Вызывает layers.append(l)
702   Записывает в result значение {"Type": layer_type, "Layers": layers,}
704 Иначе, если layer_type == "Normalize"
705   Записывает в offset, size значение serialization_load_uint32(offset, buffer)
706   Записывает в offset, mean значение serialization_load_float_array(offset, buffer, [size])
707   Записывает в offset, std значение serialization_load_float_array(offset, buffer, [size])
708   Записывает в result значение {"Type": layer_type, "Mean": mean, "Std": std,}
710 Иначе, если layer_type == "Denormalize"
711   Записывает в offset, size значение serialization_load_uint32(offset, buffer)
712   Записывает в offset, mean значение serialization_load_float_array(offset, buffer, [size])
713   Записывает в offset, std значение serialization_load_float_array(offset, buffer, [size])
714   Записывает в result значение {"Type": layer_type, "Mean": mean, "Std": std,}
716 Иначе, если layer_type == "Linear"
717   Записывает в offset, rows значение serialization_load_uint32(offset, buffer)
718   Записывает в offset, cols значение serialization_load_uint32(offset, buffer)
719   Записывает в offset, biases значение serialization_load_float_array(offset, buffer, [cols])
720   Записывает в offset, weights значение serialization_load_float_array(offset, buffer, [rows, cols])
721   Записывает в result значение {"Type": layer_type, "Weights": weights, "Biases": biases,}
723 Иначе, если layer_type == "CompressedLinear"
724   Записывает в offset, rows значение serialization_load_uint32(offset, buffer)
725   Записывает в offset, cols значение serialization_load_uint32(offset, buffer)
726   Записывает в offset, weight_offsets значение serialization_load_float_array(offset, buffer, [rows])
727   Записывает в offset, weight_scales значение serialization_load_float_array(offset, buffer, [rows])
728   Записывает в offset, biases значение serialization_load_float_array(offset, buffer, [cols])
729   Записывает в offset, weights значение serialization_load_uint16_array(offset, buffer, [rows, cols])
730   Записывает в result значение { "Type": layer_type, "Weights": weights, "WeightOffsets": weight_offsets, "WeightScales": weight_scales, "Biases": biases, }
738 Иначе, если layer_type == "MultiLinear"
739   Записывает в offset, blocks значение serialization_load_uint32(offset, buffer)
740   Записывает в offset, rows значение serialization_load_uint32(offset, buffer)
741   Записывает в offset, cols значение serialization_load_uint32(offset, buffer)
742   Записывает в offset, biases значение serialization_load_float_array(offset, buffer, [blocks, cols])
743   Записывает в offset, weights значение serialization_load_float_array( offset, buffer, [blocks, rows, cols] )
747   Записывает в result значение {"Type": layer_type, "Weights": weights, "Biases": biases,}
749 Иначе, если layer_type in ["ReLU", "TanH", "ELU", "GELU", "Softmax"]
750   Записывает в offset, size значение serialization_load_uint32(offset, buffer)
751   Записывает в result значение {"Type": layer_type, "Size": size}
753 Иначе, если layer_type == "PReLU"
754   Записывает в offset, size значение serialization_load_uint32(offset, buffer)
755   Записывает в offset, alpha значение serialization_load_float_array(offset, buffer, [size])
756   Записывает в result значение {"Type": layer_type, "Alpha": alpha,}
758 Иначе, если layer_type == "MemoryCell"
759   Записывает в offset, input_size значение serialization_load_uint32(offset, buffer)
760   Записывает в offset, output_size значение serialization_load_uint32(offset, buffer)
761   Записывает в offset, memory_size значение serialization_load_uint32(offset, buffer)
762   Записывает в offset, remember_layer значение serialization_load_layer(offset, buffer)
763   Записывает в offset, passthrough_layer значение serialization_load_layer(offset, buffer)
764   Записывает в offset, memory_update_layer значение serialization_load_layer(offset, buffer)
765   Записывает в offset, output_input_layer значение serialization_load_layer(offset, buffer)
766   Записывает в offset, output_memory_layer значение serialization_load_layer(offset, buffer)
767   Записывает в result значение { "Type": layer_type, "InputSize": input_size, "OutputSize": output_size, "MemorySize": memory_size, "RememberLayer": remember_layer, "PassthroughLayer": passthrough_layer, "MemoryUpdateLayer": memory_update_layer, "OutputInputUpdateLayer": output_input_layer, "OutputMemoryUpdateLayer": output_memory_layer, }
779 Иначе, если layer_type == "Copy"
780   Записывает в offset, size значение serialization_load_uint32(offset, buffer)
781   Записывает в result значение {"Type": layer_type, "Size": size, }
783 Иначе, если layer_type == "Concat"
784   Записывает в offset, layer_num значение serialization_load_uint32(offset, buffer)
785   Записывает в offset, input_sizes значение serialization_load_uint32_array(offset, buffer, [layer_num])
786   Записывает в offset, output_sizes значение serialization_load_uint32_array(offset, buffer, [layer_num])
787   Записывает в offset, layers значение serialization_load_layer_list(layer_num, offset, buffer)
788   Записывает в result значение {"Type": layer_type, "InputSizes": input_sizes, "OutputSizes": output_sizes, "Layers": layers,}
790 Иначе, если layer_type == "Array"
791   Записывает в offset, element_num значение serialization_load_uint32(offset, buffer)
792   Записывает в offset, element_input_size значение serialization_load_uint32(offset, buffer)
793   Записывает в offset, element_output_size значение serialization_load_uint32(offset, buffer)
794   Записывает в offset, sublayer значение serialization_load_layer(offset, buffer)
795   Записывает в result значение { "Type": layer_type, "ElementNum": element_num, "ElementInputSize": element_input_size, "ElementOutputSize": element_output_size, "SubLayer": sublayer, }
803 Иначе, если layer_type == "AggregateSet"
804   Записывает в offset, max_element_num значение serialization_load_uint32(offset, buffer)
805   Записывает в offset, element_input_size значение serialization_load_uint32(offset, buffer)
806   Записывает в offset, element_output_size значение serialization_load_uint32(offset, buffer)
807   Записывает в offset, output_encoding_size значение serialization_load_uint32(offset, buffer)
808   Записывает в offset, attention_encoding_size значение serialization_load_uint32(offset, buffer)
809   Записывает в offset, attention_head_num значение serialization_load_uint32(offset, buffer)
810   Записывает в offset, sublayer значение serialization_load_layer(offset, buffer)
811   Записывает в offset, query_layer значение serialization_load_layer(offset, buffer)
812   Записывает в offset, key_layer значение serialization_load_layer(offset, buffer)
813   Записывает в offset, value_layer значение serialization_load_layer(offset, buffer)
814   Записывает в result значение { "Type": layer_type, "MaxElementNum": max_element_num, "ElementInputSize": element_input_size, "ElementOutputSize": element_output_size, "OutputEncodingSize": output_encoding_size, "AttentionEncodingSize": attention_encoding_size, "AttentionHeadNum": attention_head_num, "SubLayer": sublayer, "QueryLayer": query_layer, "KeyLayer": key_layer, "ValueLayer": value_layer, }
828 Иначе, если layer_type == "AggregateOrExclusive"
829   Записывает в offset, layer_num значение serialization_load_uint32(offset, buffer)
830   Записывает в offset, output_encoding_size значение serialization_load_uint32(offset, buffer)
831   Записывает в offset, sublayer_input_sizes значение serialization_load_uint32_array(offset, buffer, [layer_num])
832   Записывает в offset, sublayer_output_sizes значение serialization_load_uint32_array(offset, buffer, [layer_num])
833   Записывает в offset, sub_layers значение serialization_load_layer_list(layer_num, offset, buffer)
834   Записывает в offset, encoders значение serialization_load_layer_list(layer_num, offset, buffer)
835   Записывает в result значение { "Type": layer_type, "OutputEncodingSize": output_encoding_size, "SubLayerInputSizes": sublayer_input_sizes, "SubLayerOutputSizes": sublayer_output_sizes, "SubLayers": sub_layers, "Encoders": encoders, }
844 Иначе, если layer_type == "AggregateOrInclusive"
845   Записывает в offset, layer_num значение serialization_load_uint32(offset, buffer)
846   Записывает в offset, output_encoding_size значение serialization_load_uint32(offset, buffer)
847   Записывает в offset, attention_encoding_size значение serialization_load_uint32(offset, buffer)
848   Записывает в offset, attention_head_num значение serialization_load_uint32(offset, buffer)
849   Записывает в offset, sublayer_input_sizes значение serialization_load_uint32_array(offset, buffer, [layer_num])
850   Записывает в offset, sublayer_output_sizes значение serialization_load_uint32_array(offset, buffer, [layer_num])
851   Записывает в offset, sub_layers значение serialization_load_layer_list(layer_num, offset, buffer)
852   Записывает в offset, query_layers значение serialization_load_layer_list(layer_num, offset, buffer)
853   Записывает в offset, key_layers значение serialization_load_layer_list(layer_num, offset, buffer)
854   Записывает в offset, value_layers значение serialization_load_layer_list(layer_num, offset, buffer)
855   Записывает в result значение { "Type": layer_type, "OutputEncodingSize": output_encoding_size, "AttentionEncodingSize": attention_encoding_size, "AttentionHeadNum": attention_head_num, "SubLayerInputSizes": sublayer_input_sizes, "SubLayerOutputSizes": sublayer_output_sizes, "SubLayers": sub_layers, "QueryLayers": query_layers, "KeyLayers": key_layers, "ValueLayers": value_layers, }
868 Иначе, если layer_type == "Clamp"
869   Записывает в offset, size значение serialization_load_uint32(offset, buffer)
870   Записывает в offset, min_values значение serialization_load_float_array(offset, buffer, [size])
871   Записывает в offset, max_values значение serialization_load_float_array(offset, buffer, [size])
872   Записывает в result значение {"Type": layer_type, "MinValues": min_values, "MaxValues": max_values,}
874 Иначе, если layer_type == "SparseMixtureOfExperts"
875   Записывает в offset, input_size значение serialization_load_uint32(offset, buffer)
876   Записывает в offset, output_size значение serialization_load_uint32(offset, buffer)
877   Записывает в offset, gating_layer значение serialization_load_layer(offset, buffer)
878   Записывает в offset, layer_num значение serialization_load_uint32(offset, buffer)
879   Записывает в offset, sub_layers значение serialization_load_layer_list(layer_num, offset, buffer)
880   Записывает в result значение { "Type": layer_type, "InputSize": input_size, "OutputSize": output_size, "GatingLayer": gating_layer, "SubLayers": sub_layers, }
888 Иначе, если layer_type == "LayerNorm"
889   Записывает в offset, size значение serialization_load_uint32(offset, buffer)
890   Записывает в offset, off значение serialization_load_float_array(offset, buffer, [size])
891   Записывает в offset, scale значение serialization_load_float_array(offset, buffer, [size])
892   Записывает в offset, epsilon значение serialization_load_float(offset, buffer)
893   Записывает в result значение {"Type": layer_type, "Offset": off, "Scale": scale, "Epsilon": epsilon}
895 Иначе, если layer_type == "LipschiztLinear"
896   Записывает в offset, rows значение serialization_load_uint32(offset, buffer)
897   Записывает в offset, cols значение serialization_load_uint32(offset, buffer)
898   Записывает в offset, biases значение serialization_load_float_array(offset, buffer, [cols])
899   Записывает в offset, weights значение serialization_load_float_array(offset, buffer, [rows, cols])
900   Записывает в result значение {"Type": layer_type, "Weights": weights, "Biases": biases,}
902 Иначе, если layer_type == "Tile"
903   Записывает в offset, input_size значение serialization_load_uint32(offset, buffer)
904   Записывает в offset, repeats значение serialization_load_uint32(offset, buffer)
905   Записывает в result значение {"Type": layer_type, "InputSize": input_size, "Repeats": repeats, }
907 Иначе, если layer_type == "Spread"
908   Записывает в offset, layer_num значение serialization_load_uint32(offset, buffer)
909   Записывает в offset, input_size значение serialization_load_uint32(offset, buffer)
910   Записывает в offset, output_sizes значение serialization_load_uint32_array(offset, buffer, [layer_num])
911   Записывает в offset, layers значение serialization_load_layer_list(layer_num, offset, buffer)
912   Записывает в result значение {"Type": layer_type, "InputSize": input_size, "OutputSizes": output_sizes, "Layers": layers,}
914 Иначе, если layer_type == "Slice"
915   Записывает в offset, input_size значение serialization_load_uint32(offset, buffer)
916   Записывает в offset, slice_offset значение serialization_load_uint32(offset, buffer)
917   Записывает в offset, slice_size значение serialization_load_uint32(offset, buffer)
918   Записывает в result значение {"Type": layer_type, "InputSize": input_size, "SliceOffset": slice_offset, "SliceSize": slice_size, }
920 Иначе, если layer_type == "Residual"
921   Записывает в offset, input_output_size значение serialization_load_uint32(offset, buffer)
922   Записывает в offset, sublayer значение serialization_load_layer(offset, buffer)
923   Записывает в result значение { "Type": layer_type, "InputOutputSize": input_output_size, "SubLayer": sublayer, }
929 Иначе, если layer_type == "FiLM"
930   Записывает в offset, prefix_input_size значение serialization_load_uint32(offset, buffer)
931   Записывает в offset, prefix_output_size значение serialization_load_uint32(offset, buffer)
932   Записывает в offset, condition_input_size_size значение serialization_load_uint32(offset, buffer)
933   Записывает в offset, condition_output_size_size значение serialization_load_uint32(offset, buffer)
934   Записывает в offset, postfix_input_size_size значение serialization_load_uint32(offset, buffer)
935   Записывает в offset, postfix_output_size_size значение serialization_load_uint32(offset, buffer)
936   Записывает в offset, prefix_layer значение serialization_load_layer(offset, buffer)
937   Записывает в offset, condition_layer значение serialization_load_layer(offset, buffer)
938   Записывает в offset, postfix_layer значение serialization_load_layer(offset, buffer)
939   Записывает в result значение { "Type": layer_type, "PrefixInputSize": prefix_input_size, "PrefixOutputSize": prefix_output_size, "ConditionInputSize": condition_input_size_size, "ConditionOutputSize": condition_output_size_size, "PostfixInputSize": postfix_input_size_size, "PostfixOutputSize": postfix_output_size_size, "PrefixLayer": prefix_layer, "ConditionLayer": condition_layer, "PostfixLayer": postfix_layer, }
952 Иначе, если layer_type == "GRUCell"
953   Записывает в offset, input_size значение serialization_load_uint32(offset, buffer)
954   Записывает в offset, output_size значение serialization_load_uint32(offset, buffer)
955   Записывает в offset, remember_layer значение serialization_load_layer(offset, buffer)
956   Записывает в offset, update_layer значение serialization_load_layer(offset, buffer)
957   Записывает в offset, activation_layer значение serialization_load_layer(offset, buffer)
958   Записывает в result значение { "Type": layer_type, "InputSize": input_size, "OutputSize": output_size, "RememberLayer": remember_layer, "UpdateLayer": update_layer, "ActivationLayer": activation_layer, }
967 Иначе, если layer_type == "Conv1d"
968   Записывает в offset, input_length значение serialization_load_uint32(offset, buffer)
969   Записывает в offset, in_channels значение serialization_load_uint32(offset, buffer)
970   Записывает в offset, out_channels значение serialization_load_uint32(offset, buffer)
971   Записывает в offset, kernel_size значение serialization_load_uint32(offset, buffer)
972   Записывает в offset, padding значение serialization_load_uint32(offset, buffer)
973   Записывает в offset, padding_mode значение serialization_load_uint32(offset, buffer)
974   Записывает в offset, weights значение serialization_load_float_array(offset, buffer, [out_channels, in_channels, kernel_size])
975   Записывает в offset, biases значение serialization_load_float_array(offset, buffer, [out_channels])
976   Записывает в offset, sublayer значение serialization_load_layer(offset, buffer)
977   Записывает в result значение { "Type": layer_type, "InputLength": input_length, "InChannels": in_channels, "OutChannels": out_channels, "KernelSize": kernel_size, "Padding": padding, "PaddingMode": padding_mode, "Weights": weights, "Biases": biases, "SubLayer": sublayer, }
990 Иначе, если layer_type == "Conv2d"
991   Записывает в offset, input_height значение serialization_load_uint32(offset, buffer)
992   Записывает в offset, input_width значение serialization_load_uint32(offset, buffer)
993   Записывает в offset, in_channels значение serialization_load_uint32(offset, buffer)
994   Записывает в offset, out_channels значение serialization_load_uint32(offset, buffer)
995   Записывает в offset, kernel_size значение serialization_load_uint32(offset, buffer)
996   Записывает в offset, stride значение serialization_load_uint32(offset, buffer)
997   Записывает в offset, padding значение serialization_load_uint32(offset, buffer)
998   Записывает в offset, padding_mode значение serialization_load_uint32(offset, buffer)
999   Записывает в offset, weights значение serialization_load_float_array(offset, buffer, [out_channels, in_channels, kernel_size, kernel_size])
1000   Записывает в offset, biases значение serialization_load_float_array(offset, buffer, [out_channels])
1001   Записывает в offset, sublayer значение serialization_load_layer(offset, buffer)
1002   Записывает в result значение { "Type": layer_type, "InputHeight": input_height, "InputWidth": input_width, "InChannels": in_channels, "OutChannels": out_channels, "KernelSize": kernel_size, "Stride": stride, "Padding": padding, "PaddingMode": padding_mode, "Weights": weights, "Biases": biases, "SubLayer": sublayer, }
1017 Иначе
1018   Выбрасывает исключение — raise Exception('Unknown Layer Type "%s"' % layer_type)
1020 Возвращает offset, result
```

<a id="sym-2108108"></a>

## serialization_load_layer_list

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1022 · function

```
serialization_load_layer_list(size, offset, buffer)
```

AST · строки 1022–1027

```
1023 Записывает в layers значение []
1024 Цикл — for i in range(size)
1025   Записывает в offset, layer значение serialization_load_layer(offset, buffer)
1026   Вызывает layers.append(layer)
1027 Возвращает offset, layers
```

<a id="sym-2108109"></a>

## serialization_load_model

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1030 · function

```
serialization_load_model(offset, buffer)
```

AST · строки 1030–1039

```
1032 Операция — assert offset % 64 == 0
1033 Записывает в offset, magic значение serialization_load_uint32(offset, buffer)
1034 Операция — assert magic == magic_number
1036 Записывает в offset, version значение serialization_load_uint32(offset, buffer)
1037 Операция — assert version == version_number
1039 Возвращает serialization_load_layer(offset, buffer)
```

<a id="sym-2108110"></a>

## serialization_load_model_from_file

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1042 · function

```
serialization_load_model_from_file(f)
```

AST · строки 1042–1046

```
1043 Записывает в buffer значение f.read()
1044 Записывает в offset, layer значение serialization_load_model(0, buffer)
1045 Операция — assert len(buffer) == offset
1046 Возвращает layer
```

<a id="sym-2108111"></a>

## optimize_sequence

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1059 · function

```
optimize_sequence(layer)
```

AST · строки 1059–1080

```
1060 Операция — """ Applies optimizations to sub-layers in a sequence """
1062 Если layer["Type"] == "Sequence"
1064   Вызывает print("Applying to Subsequence...")
1066   Записывает в layers значение layer["Layers"]
1068   Цикл — for i in range(len(layers))
1069     Записывает в found, optimized_layer значение optimize(layers[i])
1071     Если found
1072       Возвращает ( True, { "Type": "Sequence", "Layers": layers[:i] + [optimized_layer] + layers[i + 1 :], }, )
1080 Возвращает False, layer
```

<a id="sym-2108112"></a>

## optimize_merge_two_consecutive

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1083 · function

```
optimize_merge_two_consecutive(l0, l1)
```

AST · строки 1083–1130

```
1084 Операция — """ Attempts to merge two consecutive layers """
1086 Если l0["Type"] == "Normalize" and l1["Type"] == "Linear"
1088   Возвращает ( True, { "Type": "Linear", "Weights": l1["Weights"] / l0["Std"][:, None], "Biases": l1["Biases"] - (l0["Mean"] / l0["Std"]).dot(l1["Weights"]), }, )
1097 Если l0["Type"] == "Denormalize" and l1["Type"] == "Linear"
1099   Возвращает ( True, { "Type": "Linear", "Weights": l1["Weights"] * l0["Std"][:, None], "Biases": l1["Biases"] + l0["Mean"].dot(l1["Weights"]), }, )
1108 Если l0["Type"] == "Linear" and l1["Type"] == "Normalize"
1110   Возвращает ( True, { "Type": "Linear", "Weights": l0["Weights"] / l1["Std"], "Biases": (l0["Biases"] - l1["Mean"]) / l1["Std"], }, )
1119 Если l0["Type"] == "Linear" and l1["Type"] == "Denormalize"
1121   Возвращает ( True, { "Type": "Linear", "Weights": l0["Weights"] * l1["Std"], "Biases": (l0["Biases"] + l1["Mean"] / l1["Std"]) * l1["Std"], }, )
1130 Возвращает False, (l0, l1)
```

<a id="sym-2108113"></a>

## optimize_sequence_merge_consecutive

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1133 · function

```
optimize_sequence_merge_consecutive(layer)
```

AST · строки 1133–1163

```
1134 Операция — """ Attempts to merge consecutive layers in a sequence (e.g. Normalize, Denormalize, Linear) """
1136 Если layer["Type"] == "Sequence"
1138   Записывает в layers значение layer["Layers"]
1140   Цикл — for i in range(1, len(layers))
1142     Если layers[i - 1]["Type"] in [ "Normalize", "Denormalize", "Linear", ] and layers[i + 0]["Type"] in ["Normalize", "Denormalize", "Linear"]
1148       Записывает в found, merged значение optimize_merge_two_consecutive( layers[i - 1], layers[i + 0] )
1152       Если found
1153         Возвращает ( True, { "Type": "Sequence", "Layers": layers[: i - 1] + [merged] + layers[i + 1 :], }, )
1160       Иначе
1161         Переходит к следующей итерации — continue
1163 Возвращает False, layer
```

<a id="sym-2108114"></a>

## optimize

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1166 · function

```
optimize(layer)
```

AST · строки 1166–1190

```
1168 Записывает в iterate значение True
1169 Записывает в any_found значение False
1172 Цикл с условием — while iterate
1174   Вызывает print("Optimization Iteration...")
1176   Записывает в iterate значение False
1179   Цикл — for optimization in [optimize_sequence, optimize_sequence_merge_consecutive]
1181     Записывает в found, layer значение optimization(layer)
1184     Если found
1185       Записывает в any_found значение True
1186       Записывает в iterate значение True
1187       Выходит из ближайшего цикла или switch — break
1190 Возвращает any_found, layer
```

<a id="sym-2108115"></a>

## _softmax

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1192 · function

```
_softmax(x)
```

AST · строки 1192–1194

```
1193 Записывает в z значение np.exp(x - np.max(x, axis=-1, keepdims=True))
1194 Возвращает z / np.maxmimum(z.sum(axis=-1, keepdims=True), 1e-8)
```

<a id="sym-2108116"></a>

## _softmax_plus_one_masked

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1196 · function

```
_softmax_plus_one_masked(z, m, axis)
```

AST · строки 1196–1198

```
1197 Записывает в z_pos_max значение np.maximum(z * m, 0.0).max(axis=axis, keepdims=True)
1198 Возвращает m * (np.exp(z - z_pos_max) / (np.sum(m * np.exp(z - z_pos_max), axis=axis, keepdims=True) + 1))
```

<a id="sym-2108117"></a>

## _mask_to_count_offset

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1200 · function

```
_mask_to_count_offset(m)
```

AST · строки 1200–1203

```
1201 Записывает в m_sum значение m.astype(np.int64).sum(axis=-1)
1202 Записывает в m_off значение np.hstack([0, np.cumsum(m_sum[:-1])])
1203 Возвращает m_sum, m_off
```

<a id="sym-2108118"></a>

## _elem_count_offset_to_indices_set

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1205 · function

```
_elem_count_offset_to_indices_set(elem_off, elem_num, elem_tot)
```

AST · строки 1205–1218

```
1207 Записывает в elem_bi значение np.zeros([elem_tot], dtype=np.int64)
1208 Записывает в elem_ei значение np.zeros([elem_tot], dtype=np.int64)
1210 Записывает в offset значение 0
1211 Цикл — for bi, en in enumerate(elem_num)
1212   Записывает в elem_bi[offset:offset+en] значение bi
1213   Записывает в elem_ei[offset:offset+en] значение np.arange(en)
1214   Обновляет offset операцией += с en
1216 Операция — assert(offset == elem_tot)
1218 Возвращает elem_bi, elem_ei
```

<a id="sym-2108119"></a>

## _mask_to_indices_exclusive

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1220 · function

```
_mask_to_indices_exclusive(m)
```

AST · строки 1220–1224

```
1221 Записывает в indices значение [[] for i in range(m.shape[1])]
1222 Цикл — for i in range(m.shape[0])
1223   Вызывает indices[np.where(m[i] == 1)[0][0]].append(i)
1224 Возвращает [np.asarray(i) for i in indices]
```

<a id="sym-2108120"></a>

## _mask_to_indices_inclusive

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1226 · function

```
_mask_to_indices_inclusive(m)
```

AST · строки 1226–1231

```
1227 Записывает в indices значение [[] for i in range(m.shape[1])]
1228 Цикл — for i in range(m.shape[0])
1229   Цикл — for j in np.where(m[i] == 1)[0]
1230     Вызывает indices[j].append(i)
1231 Возвращает [np.asarray(i) for i in indices]
```

<a id="sym-2108121"></a>

## _gating_to_indices_weights

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1233 · function

```
_gating_to_indices_weights(gating)
```

AST · строки 1233–1257

```
1234 Записывает в val_sort значение gating.argsort(axis=1)
1235 Записывает в ind0 значение val_sort[:,-1]
1236 Записывает в ind1 значение val_sort[:,-2]
1237 Записывает в ind_dim0 значение np.arange(len(gating))
1238 Записывает в val0 значение gating[ind_dim0,ind0]
1239 Записывает в val1 значение gating[ind_dim0,ind1]
1241 Записывает в valexp0 значение np.exp(val0 - np.maximum(val0, val1))
1242 Записывает в valexp1 значение np.exp(val1 - np.maximum(val0, val1))
1244 Записывает в wei0 значение valexp0 / (valexp0 + valexp1)
1245 Записывает в wei1 значение valexp1 / (valexp0 + valexp1)
1247 Записывает в indices значение [[] for i in range(gating.shape[1])]
1248 Записывает в weights значение [[] for i in range(gating.shape[1])]
1249 Цикл — for i in range(gating.shape[0])
1250   Вызывает indices[ind0[i]].append(i)
1251   Вызывает indices[ind1[i]].append(i)
1252   Вызывает weights[ind0[i]].append(wei0[i])
1253   Вызывает weights[ind1[i]].append(wei1[i])
1254 Записывает в indices значение [np.asarray(i) for i in indices]
1255 Записывает в weights значение [np.asarray(w) for w in weights]
1257 Возвращает indices, weights
```

<a id="sym-2108122"></a>

## _indices_inclusive_accumulate_offsets

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1259 · function

```
_indices_inclusive_accumulate_offsets(ind, elem_off, elem_num)
```

AST · строки 1259–1273

```
1261 Записывает в elem_accum значение np.zeros_like(elem_off)
1263 Записывает в acc_off значение [[] for i in range(len(ind))]
1264 Цикл — for i in range(len(ind))
1265   Цикл — for j in range(len(ind[i]))
1266     Записывает в k значение ind[i][j]
1267     Вызывает acc_off[i].append(elem_off[k] + elem_accum[k])
1268     Обновляет elem_accum[k] операцией += с 1
1269   Записывает в acc_off[i] значение np.array(acc_off[i])
1271 Операция — assert np.all(elem_accum == elem_num)
1273 Возвращает acc_off
```

<a id="sym-2108123"></a>

## _sigmoid

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1275 · function

```
_sigmoid(x)
```

AST · строки 1275–1276

```
1276 Возвращает 1.0 / (1.0 + np.exp(-x))
```

<a id="sym-2108124"></a>

## evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu.py, строка 1278 · function

```
evaluate(layer, x)
```

AST · строки 1278–1587

```
1279 Операция — """Evaluate this layer using numpy. This is useful for verifying that the results of this 
    layer match what you get via pytorch or whatever other system is being used for training
    """
1283 Записывает в layer_type значение layer["Type"]
1285 Если layer_type == "Invalid"
1286   Выбрасывает исключение — raise Exception("Invalid Layer")
1288 Иначе, если layer_type == "Sequence"
1289   Цикл — for l in layer["Layers"]
1290     Записывает в x значение evaluate(l, x)
1291   Возвращает x
1293 Иначе, если layer_type == "Normalize"
1294   Возвращает (x - layer["Mean"]) / layer["Std"]
1296 Иначе, если layer_type == "Denormalize"
1297   Возвращает (x * layer["Std"]) + layer["Mean"]
1299 Иначе, если layer_type == "Linear"
1300   Возвращает x.dot(layer["Weights"]) + layer["Biases"]
1302 Иначе, если layer_type == "CompressedLinear"
1303   Записывает в weights значение decompress_weights( layer["Weights"], layer["WeightOffsets"], layer["WeightScales"] )
1306   Возвращает x.dot(weights) + layer["Biases"]
1308 Иначе, если layer_type == "MultiLinear"
1309   Записывает в batchnum значение x.shape[0]
1310   Записывает в blocknum значение layer["Weights"].shape[0]
1311   Записывает в inputnum значение layer["Weights"].shape[1]
1312   Записывает в outputnum значение layer["Weights"].shape[2]
1313   Записывает в x значение x.reshape([batchnum, blocknum, inputnum]).transpose([1, 0, 2])
1314   Записывает в x значение (x @ layer["Weights"]) + layer["Biases"][:, None, :]
1315   Записывает в x значение x.transpose([1, 0, 2]).reshape([batchnum, blocknum * outputnum])
1316   Возвращает x
1318 Иначе, если layer_type == "ReLU"
1319   Возвращает np.maximum(x, 0.0)
1321 Иначе, если layer_type == "ELU"
1322   Возвращает np.where(x >= 0.0, x, np.exp(x) - 1.0)
1324 Иначе, если layer_type == "GELU"
1325   Возвращает x * _sigmoid(1.702 * x)
1327 Иначе, если layer_type == "TanH"
1328   Возвращает np.tanh(x)
1330 Иначе, если layer_type == "Softmax"
1331   Возвращает _softmax(x)
1333 Иначе, если layer_type == "PReLU"
1334   Возвращает np.where(x >= 0.0, x, layer["Alpha"] * x)
1336 Иначе, если layer_type == "MemoryCell"
1337   Если layer['MemorySize'] > 0
1338     Записывает в m значение x[:,-layer['MemorySize']:]
1339     Записывает в r значение _sigmoid(evaluate(layer['RememberLayer'], x))
1340     Записывает в m_new значение (1 - r) * m + r * np.tanh(evaluate(layer['MemoryUpdateLayer'], x))
1341     Записывает в p значение _sigmoid(evaluate(layer['PassthroughLayer'], x))
1342     Записывает в y значение (1 - p) * np.tanh(evaluate(layer['OutputMemoryUpdateLayer'], m_new)) + p * np.tanh(evaluate(layer['OutputInputUpdateLayer'], x))
1343     Возвращает np.concatenate([y, m_new], axis=-1)
1344   Иначе
1345     Записывает в p значение _sigmoid(evaluate(layer['PassthroughLayer'], x))
1346     Записывает в y значение p * np.tanh(evaluate(layer['OutputInputUpdateLayer'], x))
1347     Возвращает y
1350 Иначе, если layer_type == "Copy"
1351   Возвращает x.copy()
1353 Иначе, если layer_type == "Concat"
1354   Записывает в outputs значение []
1355   Записывает в input_offset значение 0
1356   Цикл — for layer, input_size in zip(layer['Layers'], layer['InputSizes'])
1357     Вызывает outputs.append(evaluate(layer, x[:,input_offset:input_offset+input_size]))
1358     Обновляет input_offset операцией += с input_size
1360   Возвращает np.concatenate(outputs, axis=-1)
1362 Иначе, если layer_type == "Array"
1363   Записывает в batchsize значение x.shape[0]
1364   Возвращает evaluate(layer['SubLayer'], x.reshape([batchsize * layer['ElementInputSize'], -1])).reshape(batchsize, -1)
1366 Иначе, если layer_type == "AggregateSet"
1368   Записывает в elem_mask значение x[:,layer['MaxElementNum'] * layer['ElementInputSize']:]
1369   Операция — assert elem_mask.shape[1] == layer['MaxElementNum']
1371   Записывает в elem_num, elem_off значение _mask_to_count_offset(elem_mask)
1372   Записывает в elem_tot значение elem_num.sum()
1373   Записывает в elem_bi, elem_ei значение _elem_count_offset_to_indices_set(elem_off, elem_num, elem_tot)
1375   Записывает в xelem значение x[:,:layer['MaxElementNum'] * layer['ElementInputSize']].reshape([len(x), layer['MaxElementNum'], layer['ElementInputSize']])
1377   Записывает в activ значение evaluate(layer['SubLayer'], xelem[elem_bi, elem_ei])
1378   Записывает в query значение evaluate(layer['QueryLayer'], activ).reshape([elem_tot, layer['AttentionHeadNum'], layer['AttentionEncodingSize']])
1379   Записывает в key значение evaluate(layer['KeyLayer'], activ).reshape([elem_tot, layer['AttentionHeadNum'], layer['AttentionEncodingSize']])
1380   Записывает в value значение evaluate(layer['ValueLayer'], activ).reshape([elem_tot, layer['AttentionHeadNum'], layer['OutputEncodingSize']])
1382   Записывает в attention_mask значение np.zeros([len(x), layer['MaxElementNum'], layer['AttentionHeadNum']], dtype=np.float32)
1383   Записывает в attention_mask[elem_bi, elem_ei] значение 1.0
1385   Записывает в attention_padded значение np.zeros([len(x), layer['MaxElementNum'], layer['AttentionHeadNum']], dtype=np.float32)
1386   Записывает в attention_padded[elem_bi, elem_ei] значение (query * key).sum(axis=-1) / np.sqrt(layer['AttentionEncodingSize'])
1387   Записывает в attention_padded значение _softmax_plus_one_masked(attention_padded, attention_mask, axis=1)
1389   Записывает в value_padded значение np.zeros([len(x), layer['MaxElementNum'], layer['AttentionHeadNum'], layer['OutputEncodingSize']], dtype=np.float32)
1390   Записывает в value_padded[elem_bi, elem_ei] значение value
1392   Записывает в output значение np.zeros([len(x), layer['AttentionHeadNum'] * layer['OutputEncodingSize'] + 1], dtype=x.dtype)
1393   Записывает в output[:,:layer['AttentionHeadNum'] * layer['OutputEncodingSize']] значение (value_padded * attention_padded[...,None]).sum(axis=1).reshape([len(x), layer['AttentionHeadNum'] * layer['OutputEncodingSize']])
1394   Записывает в output[:,layer['AttentionHeadNum'] * layer['OutputEncodingSize']:] значение (elem_num.astype(np.float32) / float(layer['MaxElementNum']))[:,None]
1396   Возвращает output
1399 Иначе, если layer_type == "AggregateOrExclusive"
1401   Записывает в sublayer_masks значение x[:,np.max(layer['SubLayerInputSizes']):]
1402   Записывает в sublayer_indices значение _mask_to_indices_exclusive(sublayer_masks)
1404   Записывает в output значение np.zeros([x.shape[0], layer['OutputEncodingSize'] + len(layer['SubLayers'])])
1406   Цикл — for i in range(len(layer['SubLayers']))
1408     Если len(sublayer_indices[i]) == 0
1408       Переходит к следующей итерации — continue
1410     Записывает в xsub значение x[sublayer_indices[i],:layer['SubLayerInputSizes'][i]]
1411     Записывает в esub значение evaluate(layer['Encoders'][i], evaluate(layer['SubLayers'][i], xsub))
1412     Записывает в output[sublayer_indices[i],:layer['OutputEncodingSize']] значение esub
1414   Записывает в output[:,layer['OutputEncodingSize']:] значение sublayer_masks
1416   Возвращает output
1419 Иначе, если layer_type == "AggregateOrInclusive"
1421   Записывает в sublayer_input_offsets значение np.hstack([0, np.cumsum(layer['SubLayerInputSizes'][:-1])])
1422   Записывает в sublayer_masks значение x[:,np.sum(layer['SubLayerInputSizes']):]
1423   Записывает в sublayer_indices значение _mask_to_indices_inclusive(sublayer_masks)
1425   Записывает в elem_num, elem_off значение _mask_to_count_offset(sublayer_masks)
1426   Записывает в elem_tot значение np.sum(elem_num)
1427   Записывает в elem_bi, elem_ei значение _elem_count_offset_to_indices_set(elem_off, elem_num, elem_tot)
1429   Записывает в sublayer_acc_off значение _indices_inclusive_accumulate_offsets(sublayer_indices, elem_off, elem_num)
1431   Записывает в output значение np.zeros([x.shape[0], layer['AttentionHeadNum'] * layer['OutputEncodingSize'] + len(layer['SubLayers'])])
1432   Записывает в query значение np.zeros([elem_tot, layer['AttentionHeadNum'], layer['AttentionEncodingSize']])
1433   Записывает в key значение np.zeros([elem_tot, layer['AttentionHeadNum'], layer['AttentionEncodingSize']])
1434   Записывает в value значение np.zeros([elem_tot, layer['AttentionHeadNum'], layer['OutputEncodingSize']])
1436   Цикл — for i in range(len(layer['SubLayers']))
1438     Если len(sublayer_indices[i]) == 0
1438       Переходит к следующей итерации — continue
1440     Записывает в sub_o, sub_n значение sublayer_input_offsets[i], layer['SubLayerInputSizes'][i]
1441     Записывает в xsub значение x[sublayer_indices[i],sub_o:sub_o+sub_n]
1442     Записывает в xact значение evaluate(layer['SubLayers'][i], xsub)
1444     Записывает в query[sublayer_acc_off[i]] значение evaluate(layer['QueryLayers'][i], xact).reshape([len(sublayer_indices[i]), layer['AttentionHeadNum'], layer['AttentionEncodingSize']])
1445     Записывает в key[sublayer_acc_off[i]] значение evaluate(layer['KeyLayers'][i], xact).reshape([len(sublayer_indices[i]), layer['AttentionHeadNum'], layer['AttentionEncodingSize']])
1446     Записывает в value[sublayer_acc_off[i]] значение evaluate(layer['ValueLayers'][i], xact).reshape([len(sublayer_indices[i]), layer['AttentionHeadNum'], layer['OutputEncodingSize']])
1449   Записывает в attention_mask значение np.zeros([len(x), len(layer['SubLayers']), layer['AttentionHeadNum']], dtype=np.float32)
1450   Записывает в attention_mask[elem_bi, elem_ei] значение 1.0
1452   Записывает в attention_padded значение np.zeros([len(x), len(layer['SubLayers']), layer['AttentionHeadNum']], dtype=np.float32)
1453   Записывает в attention_padded[elem_bi, elem_ei] значение (query * key).sum(axis=-1) / np.sqrt(layer['AttentionEncodingSize'])
1454   Записывает в attention_padded значение _softmax_plus_one_masked(attention_padded, attention_mask, axis=1)
1456   Записывает в value_padded значение np.zeros([len(x), len(layer['SubLayers']), layer['AttentionHeadNum'], layer['OutputEncodingSize']], dtype=np.float32)
1457   Записывает в value_padded[elem_bi, elem_ei] значение value
1459   Записывает в output значение np.zeros([len(x), layer['AttentionHeadNum'] * layer['OutputEncodingSize'] + len(layer['SubLayers'])], dtype=x.dtype)
1460   Записывает в output[:,:layer['AttentionHeadNum'] * layer['OutputEncodingSize']] значение (value_padded * attention_padded[...,None]).sum(axis=1).reshape([len(x), layer['AttentionHeadNum'] * layer['OutputEncodingSize']])
1461   Записывает в output[:,layer['AttentionHeadNum'] * layer['OutputEncodingSize']:] значение sublayer_masks
1463   Возвращает output
1465 Иначе, если layer_type == "Clamp"
1466   Возвращает np.clip(x, layer["MinValues"], layer["MaxValues"])
1468 Иначе, если layer_type == "SparseMixtureOfExperts"
1470   Записывает в gating_values значение evaluate(layer['GatingLayer'], x)
1472   Записывает в sublayer_indices, sublayer_weights значение _gating_to_indices_weights(gating_values)
1474   Записывает в output значение np.zeros([len(x), layer['OutputSize']], dtype=np.float32)
1476   Цикл — for i, (bis, wei) in enumerate(zip(sublayer_indices, sublayer_weights))
1478     Если len(bis) == 0
1478       Переходит к следующей итерации — continue
1480     Обновляет output[bis] операцией += с wei[:,None] * evaluate(layer['SubLayers'][i], x[bis])
1482   Возвращает output
1484 Иначе, если layer_type == "LayerNorm"
1485   Записывает в x значение (x - x.mean(axis=-1)[...,None]) / np.sqrt(x.var(axis=-1)[...,None] + layer['Epsilon'])
1486   Возвращает x * layer['Scale'] + layer['Offset']
1488 Иначе, если layer_type == "LipschiztLinear"
1489   Возвращает x.dot(layer["Weights"]) + layer["Biases"]
1491 Иначе, если layer_type == "Tile"
1492   Возвращает np.tile(x, (1, layer['Repeats']))
1494 Иначе, если layer_type == "Spread"
1495   Записывает в outputs значение []
1496   Цикл — for layer in layer['Layers']
1497     Вызывает outputs.append(evaluate(layer, x))
1499   Возвращает np.concatenate(outputs, axis=-1)
1501 Иначе, если layer_type == "Slice"
1502   Возвращает x[:,layer['SliceOffset']:layer['SliceOffset']+layer['SliceSize']].copy()
1504 Иначе, если layer_type == "Residual"
1505   Возвращает x + evaluate(layer['SubLayer'], x)
1507 Иначе, если layer_type == "FiLM"
1508   Записывает в prefix значение evaluate(layer['PrefixLayer'], x[:,:layer['PrefixInputSize']])
1509   Записывает в cond значение evaluate(layer['PrefixLayer'], x[:,layer['PrefixInputSize']:])
1510   Возвращает evaluate(layer['PostfixLayer'], prefix * cond[:,:layer['PrefixOutputSize']] + cond[:,layer['PrefixOutputSize']:])
1513 Иначе, если layer_type == "GRUCell"
1514   Записывает в r значение _sigmoid(evaluate(layer['RememberLayer'], x))
1515   Записывает в z значение _sigmoid(evaluate(layer['UpdateLayer'], x))
1516   Записывает в x_mask значение np.concatenate([np.ones([len(x), layer['InputSize']]), r], axis=-1)
1517   Записывает в y значение (1 - z) * x[:,layer['InputSize']:] + z * np.tanh(evaluate(layer['ActivationLayer'], x_mask * x))
1518   Возвращает np.concatenate([y, y], axis=-1)
1520 Иначе, если layer_type == "Conv1d"
1524   Записывает в sublayer_out значение evaluate(layer['SubLayer'], x)
1526   Записывает в batch_size значение sublayer_out.shape[0]
1528   Записывает в input_length значение layer['InputLength']
1529   Записывает в in_channels значение layer['InChannels']
1530   Записывает в out_channels значение layer['OutChannels']
1531   Записывает в kernel_size значение layer['KernelSize']
1532   Записывает в padding значение layer['Padding']
1536   Записывает в padding_modes значение { 0: "constant", # Zeros 1: "wrap", # Circular }
1540   Записывает в padding_mode значение padding_modes[layer['PaddingMode']]
1542   Записывает в x значение sublayer_out.reshape(batch_size, in_channels, input_length)
1543   Записывает в x значение np.pad(x, ((0,0), (0,0), (padding, padding)), mode=padding_mode)
1545   Записывает в output_length значение input_length + 2 * padding - kernel_size + 1
1546   Записывает в windows значение np.stack([x[:,:,i:i+output_length] for i in range(kernel_size)], axis=-1)
1548   Записывает в convolution значение np.tensordot(windows, layer['Weights'], axes=([1,3],[1,2]))
1549   Записывает в y значение np.transpose(convolution, (0,2,1)) + layer['Biases'][None, :, None]
1550   Возвращает y.reshape(batch_size, -1)
1552 Иначе, если layer_type == "Conv2d"
1556   Записывает в sublayer_out значение evaluate(layer['SubLayer'], x)
1558   Записывает в batch_size значение sublayer_out.shape[0]
1560   Записывает в in_height значение layer['InputHeight']
1561   Записывает в in_width значение layer['InputWidth']
1562   Записывает в in_channels значение layer['InChannels']
1563   Записывает в out_channels значение layer['OutChannels']
1564   Записывает в kernel_size значение layer['KernelSize']
1565   Записывает в stride значение layer['Stride']
1566   Записывает в padding значение layer['Padding']
1570   Записывает в padding_modes значение { 0: "constant", # Zeros }
1573   Записывает в padding_mode значение padding_modes[layer['PaddingMode']]
1575   Записывает в x значение sublayer_out.reshape(batch_size, in_channels, in_height, in_width)
1576   Записывает в x значение np.pad(x, ((0,0), (0,0), (padding, padding), (padding, padding)), mode=padding_mode)
1578   Записывает в patches значение sliding_window_view(x, window_shape=(kernel_size, kernel_size), axis=(2,3))
1580   Записывает в windows значение patches[:,:,::stride,::stride,:,:]
1582   Записывает в convolution значение np.tensordot(windows, layer['Weights'], axes=([1,4,5],[1,2,3]))
1583   Записывает в y значение np.transpose(convolution, (0,3,1,2)) + layer['Biases'][None, :, None, None]
1584   Возвращает y.reshape(batch_size, -1)
1586 Иначе
1587   Выбрасывает исключение — raise Exception('Unknown Layer Type "%s"' % layer_type)
```

<a id="sym-2108125"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 32 · function

```
__init__(self, size)
```

AST · строки 32–34

```
33 Вызывает super(ReLU, self).__init__()
34 Записывает в self.size значение size
```

<a id="sym-2108126"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 36 · function

```
forward(self, x)
```

AST · строки 36–37

```
37 Возвращает torch.relu(x)
```

<a id="sym-2108127"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 42 · function

```
__init__(self, size)
```

AST · строки 42–44

```
43 Вызывает super(ELU, self).__init__()
44 Записывает в self.size значение size
```

<a id="sym-2108128"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 46 · function

```
forward(self, x)
```

AST · строки 46–47

```
47 Возвращает F.elu(x)
```

<a id="sym-2108129"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 51 · function

```
__init__(self, size)
```

AST · строки 51–53

```
52 Вызывает super(GELU, self).__init__()
53 Записывает в self.size значение size
```

<a id="sym-2108130"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 55 · function

```
forward(self, x)
```

AST · строки 55–56

```
56 Возвращает x * F.sigmoid(1.702 * x)
```

<a id="sym-2108131"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 61 · function

```
__init__(self, size)
```

AST · строки 61–63

```
62 Вызывает super(TanH, self).__init__()
63 Записывает в self.size значение size
```

<a id="sym-2108132"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 65 · function

```
forward(self, x)
```

AST · строки 65–66

```
66 Возвращает torch.tanh(x)
```

<a id="sym-2108133"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 71 · function

```
__init__(self, size)
```

AST · строки 71–73

```
72 Вызывает super(Softmax, self).__init__()
73 Записывает в self.size значение size
```

<a id="sym-2108134"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 75 · function

```
forward(self, x)
```

AST · строки 75–76

```
76 Возвращает torch.softmax(x, dim=-1)
```

<a id="sym-2108135"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 80 · function

```
__init__(self, size, device)
```

AST · строки 80–84

```
81 Вызывает super(Normalize, self).__init__()
82 Записывает в self.size значение int(size)
83 Записывает в self.mean значение nn.Parameter(torch.zeros([self.size], device=device))
84 Записывает в self.std значение nn.Parameter(torch.ones([self.size], device=device))
```

<a id="sym-2108136"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 86 · function

```
forward(self, x)
```

AST · строки 86–87

```
87 Возвращает (x - self.mean) / self.std
```

<a id="sym-2108137"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 92 · function

```
__init__(self, size, device)
```

AST · строки 92–96

```
93 Вызывает super(Denormalize, self).__init__()
94 Записывает в self.size значение int(size)
95 Записывает в self.mean значение nn.Parameter(torch.zeros([self.size], device=device))
96 Записывает в self.std значение nn.Parameter(torch.ones([self.size], device=device))
```

<a id="sym-2108138"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 98 · function

```
forward(self, x)
```

AST · строки 98–99

```
99 Возвращает x * self.std + self.mean
```

<a id="sym-2108139"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 104 · function

```
__init__(self, rows, cols, device)
```

AST · строки 104–107

```
105 Вызывает super(Linear, self).__init__()
106 Записывает в self.weight значение nn.Parameter(torch.zeros([rows, cols], device=device))
107 Записывает в self.bias значение nn.Parameter(torch.zeros([cols], device=device))
```

<a id="sym-2108140"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 109 · function

```
forward(self, x)
```

AST · строки 109–110

```
110 Возвращает torch.matmul(x, self.weight) + self.bias
```

<a id="sym-2108141"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 115 · function

```
__init__(self, rows, cols, device)
```

AST · строки 115–118

```
116 Вызывает super(CompressedLinear, self).__init__()
117 Записывает в self.weight значение nn.Parameter(torch.zeros([rows, cols], device=device))
118 Записывает в self.bias значение nn.Parameter(torch.zeros([cols], device=device))
```

<a id="sym-2108142"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 120 · function

```
forward(self, x)
```

AST · строки 120–121

```
121 Возвращает torch.matmul(x, self.weight) + self.bias
```

<a id="sym-2108143"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 145 · function

```
__init__(self, input_size, output_size, memory_size, remember_layer, passthrough_layer, memory_update_layer, output_input_update_layer, output_memory_update_layer)
```

AST · строки 145–164

```
155 Вызывает super(MemoryCell, self).__init__()
157 Записывает в self.input_size значение input_size
158 Записывает в self.output_size значение output_size
159 Записывает в self.memory_size значение memory_size
160 Записывает в self.Wr значение remember_layer
161 Записывает в self.Wp значение passthrough_layer
162 Записывает в self.Wn значение memory_update_layer
163 Записывает в self.Wz значение output_input_update_layer
164 Записывает в self.Wy значение output_memory_update_layer
```

<a id="sym-2108144"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 166 · function

```
forward(self, x)
```

AST · строки 166–183

```
169 Записывает в m значение x[:,self.input_size:]
172 Записывает в r значение torch.sigmoid(self.Wr(x))
175 Записывает в m_new значение (1 - r) * m + r * torch.tanh(self.Wn(x))
178 Записывает в p значение torch.sigmoid(self.Wp(x))
181 Записывает в y значение (1 - p) * torch.tanh(self.Wy(m_new)) + p * torch.tanh(self.Wz(x))
183 Возвращает torch.cat([y, m_new], dim=-1)
```

<a id="sym-2108145"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 188 · function

```
__init__(self, input_size, output_size, remember_layer, update_layer, activation_layer)
```

AST · строки 188–201

```
195 Вызывает super(GRUCell, self).__init__()
197 Записывает в self.input_size значение input_size
198 Записывает в self.output_size значение output_size
199 Записывает в self.Wr значение remember_layer
200 Записывает в self.Wz значение update_layer
201 Записывает в self.Wh значение activation_layer
```

<a id="sym-2108146"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 203 · function

```
forward(self, x)
```

AST · строки 203–217

```
206 Записывает в r значение torch.sigmoid(self.Wr(x))
209 Записывает в z значение torch.sigmoid(self.Wz(x))
212 Записывает в x_mask значение torch.cat([torch.ones([len(x), self.input_size], device=x.device), r], dim=-1)
215 Записывает в y значение (1 - z) * x[:,self.input_size:] + z * torch.tanh(self.Wh(x_mask * x))
217 Возвращает torch.cat([y, y], dim=-1)
```

<a id="sym-2108147"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 222 · function

```
__init__(self, size)
```

AST · строки 222–224

```
223 Вызывает super(Copy, self).__init__()
224 Записывает в self.size значение size
```

<a id="sym-2108148"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 226 · function

```
forward(self, x)
```

AST · строки 226–227

```
227 Возвращает x
```

<a id="sym-2108149"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 232 · function

```
__init__(self, input_sizes, output_sizes, layers)
```

AST · строки 232–237

```
233 Вызывает super(Concat, self).__init__()
234 Записывает в self.input_sizes значение input_sizes
235 Записывает в self.output_sizes значение output_sizes
236 Записывает в self.layers значение nn.ModuleList(layers)
237 Записывает в self.input_offsets значение np.hstack([0, np.cumsum(self.input_sizes[:-1], dtype=np.int64)])
```

<a id="sym-2108150"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 239 · function

```
forward(self, x)
```

AST · строки 239–244

```
240 Возвращает torch.cat([ layer(x[:,in_off:in_off+in_size]) for (in_off, in_size, layer) in zip(self.input_offsets, self.input_sizes, self.layers) ], dim=-1)
```

<a id="sym-2108151"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 249 · function

```
__init__(self, element_num, element_input_size, element_output_size, sublayer)
```

AST · строки 249–254

```
250 Вызывает super(Array, self).__init__()
251 Записывает в self.element_num значение element_num
252 Записывает в self.element_input_size значение element_input_size
253 Записывает в self.element_output_size значение element_output_size
254 Записывает в self.sublayer значение sublayer
```

<a id="sym-2108152"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 256 · function

```
forward(self, x)
```

AST · строки 256–258

```
257 Записывает в batchsize значение x.shape[0]
258 Возвращает self.sublayer(x.reshape([batchsize * self.element_num, -1])).reshape([batchsize, -1])
```

<a id="sym-2108153"></a>

## _softmax_plus_one_masked

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 261 · function

```
_softmax_plus_one_masked(z, m, dim)
```

AST · строки 261–263

```
262 Записывает в z_pos_max значение F.relu(z * m).max(dim=dim, keepdim=True).values
263 Возвращает m * (torch.exp(z - z_pos_max) / (torch.sum(m * torch.exp(z - z_pos_max), dim=dim, keepdim=True) + 1))
```

<a id="sym-2108154"></a>

## _mask_to_count_offset

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 265 · function

```
_mask_to_count_offset(m)
```

AST · строки 265–268

```
266 Записывает в m_sum значение m.astype(np.int64).sum(axis=-1)
267 Записывает в m_off значение np.hstack([0, np.cumsum(m_sum[:-1], dtype=np.int64)])
268 Возвращает m_sum, m_off
```

<a id="sym-2108155"></a>

## _elem_count_offset_to_indices_set

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 270 · function

```
_elem_count_offset_to_indices_set(elem_off, elem_num, elem_tot, device)
```

AST · строки 270–285

```
272 Записывает в elem_bi значение np.zeros([elem_tot], dtype=np.int64)
273 Записывает в elem_ei значение np.zeros([elem_tot], dtype=np.int64)
275 Записывает в offset значение 0
276 Цикл — for bi, en in enumerate(elem_num)
277   Записывает в elem_bi[offset:offset+en] значение bi
278   Записывает в elem_ei[offset:offset+en] значение np.arange(en)
279   Обновляет offset операцией += с en
281 Операция — assert(offset == elem_tot)
283 Возвращает ( torch.as_tensor(elem_bi, device=device), torch.as_tensor(elem_ei, device=device))
```

<a id="sym-2108156"></a>

## _mask_to_indices_exclusive

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 287 · function

```
_mask_to_indices_exclusive(m, device)
```

AST · строки 287–291

```
288 Записывает в indices значение [[] for i in range(m.shape[1])]
289 Цикл — for i in range(m.shape[0])
290   Вызывает indices[np.where(m[i] == 1)[0][0]].append(i)
291 Возвращает [torch.as_tensor(i, dtype=torch.long, device=device) for i in indices]
```

<a id="sym-2108157"></a>

## _mask_to_indices_inclusive

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 293 · function

```
_mask_to_indices_inclusive(m, device)
```

AST · строки 293–298

```
294 Записывает в indices значение [[] for i in range(m.shape[1])]
295 Цикл — for i in range(m.shape[0])
296   Цикл — for j in np.where(m[i] == 1)[0]
297     Вызывает indices[j].append(i)
298 Возвращает [torch.as_tensor(i, dtype=torch.long, device=device) for i in indices]
```

<a id="sym-2108158"></a>

## _gating_to_indices_weights

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 301 · function

```
_gating_to_indices_weights(gating, device)
```

AST · строки 301–331

```
302 Записывает в val_sort значение gating.argsort(dim=1)
303 Записывает в ind0 значение val_sort[:,-1]
304 Записывает в ind1 значение val_sort[:,-2]
305 Записывает в ind_dim0 значение torch.arange(len(gating), device=device)
306 Записывает в val0 значение gating[ind_dim0,ind0]
307 Записывает в val1 значение gating[ind_dim0,ind1]
309 Записывает в valexp0 значение torch.exp(val0 - torch.maximum(val0, val1))
310 Записывает в valexp1 значение torch.exp(val1 - torch.maximum(val0, val1))
312 Записывает в wei0 значение valexp0 / (valexp0 + valexp1)
313 Записывает в wei1 значение valexp1 / (valexp0 + valexp1)
315 В контексте — with torch.no_grad()
316   Записывает в ind0_np значение ind0.cpu().numpy()
317   Записывает в ind1_np значение ind1.cpu().numpy()
318   Записывает в wei0_np значение wei0.cpu().numpy()
319   Записывает в wei1_np значение wei1.cpu().numpy()
321   Записывает в indices значение [[] for i in range(gating.shape[1])]
322   Записывает в weights значение [[] for i in range(gating.shape[1])]
323   Цикл — for i in range(gating.shape[0])
324     Вызывает indices[ind0_np[i]].append(i)
325     Вызывает indices[ind1_np[i]].append(i)
326     Вызывает weights[ind0_np[i]].append(wei0_np[i])
327     Вызывает weights[ind1_np[i]].append(wei1_np[i])
328   Записывает в indices значение [torch.as_tensor(i, dtype=torch.long, device=device) for i in indices]
329   Записывает в weights значение [torch.as_tensor(w, dtype=torch.float32, device=device) for w in weights]
331 Возвращает indices, weights
```

<a id="sym-2108159"></a>

## _indices_inclusive_accumulate_offsets

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 334 · function

```
_indices_inclusive_accumulate_offsets(ind, elem_off, elem_num, device)
```

AST · строки 334–348

```
336 Записывает в elem_accum значение np.zeros_like(elem_off)
338 Записывает в acc_off значение [[] for i in range(len(ind))]
339 Цикл — for i in range(len(ind))
340   Цикл — for j in range(len(ind[i]))
341     Записывает в k значение ind[i][j]
342     Вызывает acc_off[i].append(elem_off[k] + elem_accum[k])
343     Обновляет elem_accum[k] операцией += с 1
344   Записывает в acc_off[i] значение torch.as_tensor(acc_off[i], dtype=torch.long, device=device)
346 Операция — assert np.all(elem_accum == elem_num)
348 Возвращает acc_off
```

<a id="sym-2108160"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 353 · function

```
__init__(self, max_element_num, element_input_size, element_output_size, output_encoding_size, attention_encoding_size, attention_head_num, sublayer, query_layer, key_layer, value_layer, device)
```

AST · строки 353–376

```
365 Вызывает super(AggregateSet, self).__init__()
367 Записывает в self.max_element_num значение max_element_num
368 Записывает в self.element_input_size значение element_input_size
369 Записывает в self.element_output_size значение element_output_size
370 Записывает в self.output_encoding_size значение output_encoding_size
371 Записывает в self.attention_encoding_size значение attention_encoding_size
372 Записывает в self.attention_head_num значение attention_head_num
373 Записывает в self.sublayer значение sublayer
374 Записывает в self.query_layer значение query_layer
375 Записывает в self.key_layer значение key_layer
376 Записывает в self.value_layer значение value_layer
```

<a id="sym-2108161"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 378 · function

```
forward(self, x)
```

AST · строки 378–410

```
380 Записывает в elem_mask значение x[:,self.max_element_num * self.element_input_size:]
382 В контексте — with torch.no_grad()
383   Записывает в elem_mask_np значение elem_mask.cpu().numpy()
384   Операция — assert elem_mask_np.shape[1] == self.max_element_num
385   Записывает в elem_num, elem_off значение _mask_to_count_offset(elem_mask_np)
386   Записывает в elem_tot значение elem_num.sum()
387   Записывает в elem_bi, elem_ei значение _elem_count_offset_to_indices_set(elem_off, elem_num, elem_tot, x.device)
389 Записывает в xelem значение x[:,:self.max_element_num * self.element_input_size].reshape([len(x), self.max_element_num, self.element_input_size])
391 Записывает в activ значение self.sublayer(xelem[elem_bi, elem_ei])
392 Записывает в query значение self.query_layer(activ).reshape([elem_tot, self.attention_head_num, self.attention_encoding_size])
393 Записывает в key значение self.key_layer(activ).reshape([elem_tot, self.attention_head_num, self.attention_encoding_size])
394 Записывает в value значение self.value_layer(activ).reshape([elem_tot, self.attention_head_num, self.output_encoding_size])
396 Записывает в attention_mask значение torch.zeros([len(x), self.max_element_num, self.attention_head_num], dtype=torch.float32, device=x.device)
397 Записывает в attention_mask[elem_bi, elem_ei] значение 1.0
399 Записывает в attention_padded значение torch.zeros([len(x), self.max_element_num, self.attention_head_num], dtype=torch.float32, device=x.device)
400 Записывает в attention_padded[elem_bi, elem_ei] значение (query * key).sum(dim=-1) / np.sqrt(self.attention_encoding_size)
401 Записывает в attention_padded значение _softmax_plus_one_masked(attention_padded, attention_mask, dim=1)
403 Записывает в value_padded значение torch.zeros([len(x), self.max_element_num, self.attention_head_num, self.output_encoding_size], dtype=torch.float32, device=x.device)
404 Записывает в value_padded[elem_bi, elem_ei] значение value
406 Записывает в output значение torch.zeros([len(x), self.attention_head_num * self.output_encoding_size + 1], dtype=x.dtype, device=x.device)
407 Записывает в output[:,:self.attention_head_num * self.output_encoding_size] значение (value_padded * attention_padded[...,None]).sum(dim=1).reshape([len(x), self.attention_head_num * self.output_encoding_size])
408 Записывает в output[:,self.attention_head_num * self.output_encoding_size:] значение (torch.as_tensor(elem_num.astype(np.float32) / float(self.max_element_num), dtype=torch.float32, device=x.device))[:,None]
410 Возвращает output
```

<a id="sym-2108162"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 415 · function

```
__init__(self, output_encoding_size, sublayer_input_sizes, sublayer_output_sizes, sublayers, encoders)
```

AST · строки 415–428

```
421 Вызывает super(AggregateOrExclusive, self).__init__()
423 Записывает в self.output_encoding_size значение output_encoding_size
424 Записывает в self.sublayer_input_sizes значение sublayer_input_sizes
425 Записывает в self.sublayer_output_sizes значение sublayer_output_sizes
426 Записывает в self.sublayers значение nn.ModuleList(sublayers)
427 Записывает в self.encoders значение nn.ModuleList(encoders)
428 Записывает в self.max_sublayer_input_size значение np.max(sublayer_input_sizes)
```

<a id="sym-2108163"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 430 · function

```
forward(self, x)
```

AST · строки 430–449

```
432 Записывает в sublayer_mask значение x[:,self.max_sublayer_input_size:]
434 В контексте — with torch.no_grad()
435   Записывает в sublayer_mask_np значение sublayer_mask.cpu().numpy()
436   Записывает в sublayer_indices значение _mask_to_indices_exclusive(sublayer_mask_np, device=x.device)
438 Записывает в output значение torch.empty([x.shape[0], self.output_encoding_size + len(self.sublayers)], device=x.device)
440 Цикл — for i in range(len(self.sublayers))
442   Если len(sublayer_indices[i]) == 0
442     Переходит к следующей итерации — continue
444   Записывает в xsub значение x[sublayer_indices[i],:self.sublayer_input_sizes[i]]
445   Записывает в output[sublayer_indices[i],:self.output_encoding_size] значение self.encoders[i](self.sublayers[i](xsub))
447 Записывает в output[:,self.output_encoding_size:] значение sublayer_mask
449 Возвращает output
```

<a id="sym-2108164"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 454 · function

```
__init__(self, output_encoding_size, attention_encoding_size, attention_head_num, sublayer_input_sizes, sublayer_output_sizes, sublayers, query_layers, key_layers, value_layers, device)
```

AST · строки 454–477

```
465 Вызывает super(AggregateOrInclusive, self).__init__()
467 Записывает в self.output_encoding_size значение output_encoding_size
468 Записывает в self.attention_encoding_size значение attention_encoding_size
469 Записывает в self.attention_head_num значение attention_head_num
470 Записывает в self.sublayer_input_sizes значение sublayer_input_sizes
471 Записывает в self.sublayer_output_sizes значение sublayer_output_sizes
472 Записывает в self.sublayers значение nn.ModuleList(sublayers)
473 Записывает в self.query_layers значение nn.ModuleList(query_layers)
474 Записывает в self.key_layers значение nn.ModuleList(key_layers)
475 Записывает в self.value_layers значение nn.ModuleList(value_layers)
476 Записывает в self.sublayer_input_offsets значение np.hstack([0, np.cumsum(sublayer_input_sizes[:-1], dtype=np.int64)])
477 Записывает в self.total_sublayer_input_size значение np.sum(self.sublayer_input_sizes)
```

<a id="sym-2108165"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 480 · function

```
forward(self, x)
```

AST · строки 480–524

```
482 Записывает в sublayer_mask значение x[:,self.total_sublayer_input_size:]
484 В контексте — with torch.no_grad()
485   Записывает в sublayer_mask_np значение sublayer_mask.cpu().numpy()
486   Записывает в sublayer_indices значение _mask_to_indices_inclusive(sublayer_mask_np, device=x.device)
487   Записывает в sublayer_indices_np значение [i.cpu().numpy() for i in sublayer_indices]
488   Записывает в elem_num, elem_off значение _mask_to_count_offset(sublayer_mask_np)
489   Записывает в elem_tot значение np.sum(elem_num)
490   Записывает в elem_accum значение np.zeros_like(elem_num)
491   Записывает в elem_bi, elem_ei значение _elem_count_offset_to_indices_set(elem_off, elem_num, elem_tot, x.device)
493   Записывает в sublayer_acc_off значение _indices_inclusive_accumulate_offsets(sublayer_indices_np, elem_off, elem_num, x.device)
495 Записывает в query значение torch.zeros([elem_tot, self.attention_head_num, self.attention_encoding_size], dtype=torch.float32, device=x.device)
496 Записывает в key значение torch.zeros([elem_tot, self.attention_head_num, self.attention_encoding_size], dtype=torch.float32, device=x.device)
497 Записывает в value значение torch.zeros([elem_tot, self.attention_head_num, self.output_encoding_size], dtype=torch.float32, device=x.device)
499 Цикл — for i, bis in enumerate(sublayer_indices)
501   Если len(bis) == 0
501     Переходит к следующей итерации — continue
503   Записывает в sub_o, sub_n значение self.sublayer_input_offsets[i], self.sublayer_input_sizes[i]
504   Записывает в xact значение self.sublayers[i](x[bis,sub_o:sub_o+sub_n])
506   Записывает в query[sublayer_acc_off[i]] значение self.query_layers[i](xact).reshape([len(bis), self.attention_head_num, self.attention_encoding_size])
507   Записывает в key[sublayer_acc_off[i]] значение self.key_layers[i](xact).reshape([len(bis), self.attention_head_num, self.attention_encoding_size])
508   Записывает в value[sublayer_acc_off[i]] значение self.value_layers[i](xact).reshape([len(bis), self.attention_head_num, self.output_encoding_size])
510 Записывает в attention_mask значение torch.zeros([len(x), len(self.sublayers), self.attention_head_num], dtype=torch.float32, device=x.device)
511 Записывает в attention_mask[elem_bi, elem_ei] значение 1.0
513 Записывает в attention_padded значение torch.zeros([len(x), len(self.sublayers), self.attention_head_num], dtype=torch.float32, device=x.device)
514 Записывает в attention_padded[elem_bi, elem_ei] значение (query * key).sum(dim=-1) / np.sqrt(self.attention_encoding_size)
515 Записывает в attention_padded значение _softmax_plus_one_masked(attention_padded, attention_mask, dim=1)
517 Записывает в value_padded значение torch.zeros([len(x), len(self.sublayers), self.attention_head_num, self.output_encoding_size], dtype=torch.float32, device=x.device)
518 Записывает в value_padded[elem_bi, elem_ei] значение value
520 Записывает в output значение torch.zeros([len(x), self.attention_head_num * self.output_encoding_size + len(self.sublayers)], dtype=torch.float32, device=x.device)
521 Записывает в output[:,:self.attention_head_num * self.output_encoding_size] значение (value_padded * attention_padded[...,None]).sum(dim=1).reshape([len(x), self.attention_head_num * self.output_encoding_size])
522 Записывает в output[:,self.attention_head_num * self.output_encoding_size:] значение sublayer_mask
524 Возвращает output
```

<a id="sym-2108166"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 529 · function

```
__init__(self, size, device)
```

AST · строки 529–533

```
530 Вызывает super(Clamp, self).__init__()
531 Записывает в self.size значение int(size)
532 Записывает в self.min_values значение nn.Parameter(torch.zeros([self.size], device=device), requires_grad=False)
533 Записывает в self.max_values значение nn.Parameter(torch.zeros([self.size], device=device), requires_grad=False)
```

<a id="sym-2108167"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 535 · function

```
forward(self, x)
```

AST · строки 535–536

```
536 Возвращает torch.clamp(x, self.min_values, self.max_values)
```

<a id="sym-2108168"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 541 · function

```
__init__(self, input_size, output_size, gating_layer, sublayers, device)
```

AST · строки 541–552

```
547 Вызывает super(SparseMixtureOfExperts, self).__init__()
549 Записывает в self.input_size значение input_size
550 Записывает в self.output_size значение output_size
551 Записывает в self.gating_layer значение gating_layer
552 Записывает в self.sublayers значение nn.ModuleList(sublayers)
```

<a id="sym-2108169"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 554 · function

```
forward(self, x)
```

AST · строки 554–572

```
556 Записывает в gating_values значение self.gating_layer(x)
558 Записывает в sublayer_indices, sublayer_weights значение _gating_to_indices_weights(gating_values, device=x.device)
560 Записывает в output значение torch.zeros([len(x), self.output_size], dtype=torch.float32, device=x.device)
562 Цикл — for i, (bis, wei) in enumerate(zip(sublayer_indices, sublayer_weights))
564   Если len(bis) == 0
564     Переходит к следующей итерации — continue
566   Обновляет output[bis] операцией += с wei[:,None] * self.sublayers[i](x[bis])
568 Записывает в avg_prob значение F.softmax(gating_values, dim=-1).mean(dim=0)
570 Записывает в self.loss значение (avg_prob * torch.log(avg_prob * gating_values.shape[1] + 1e-8)).sum(dim=-1)
572 Возвращает output
```

<a id="sym-2108170"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 577 · function

```
__init__(self, size, device)
```

AST · строки 577–582

```
578 Вызывает super(LayerNorm, self).__init__()
579 Записывает в self.size значение int(size)
580 Записывает в self.offset значение nn.Parameter(torch.zeros([self.size], device=device))
581 Записывает в self.scale значение nn.Parameter(torch.ones([self.size], device=device))
582 Записывает в self.epsilon значение 1e-5
```

<a id="sym-2108171"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 584 · function

```
forward(self, x)
```

AST · строки 584–586

```
585 Записывает в x значение (x - x.mean(dim=-1)[...,None]) / torch.sqrt(x.var(dim=-1)[...,None] + self.epsilon)
586 Возвращает x * self.scale + self.offset
```

<a id="sym-2108172"></a>

## _softplus

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 589 · function

```
_softplus(x)
```

AST · строки 589–590

```
590 Возвращает np.logaddexp(0, x)
```

<a id="sym-2108173"></a>

## _lipschizt_normalize

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 592 · function

```
_lipschizt_normalize(c, W)
```

AST · строки 592–594

```
593 Записывает в scale значение np.minimum(_softplus(c) / np.maximum(np.sum(abs(W), axis=0), 1e-7), 1.0)
594 Возвращает scale[None] * W
```

<a id="sym-2108174"></a>

## _lipschizt_init

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 596 · function

```
_lipschizt_init(W)
```

AST · строки 596–597

```
597 Возвращает np.max(np.sum(np.abs(W), axis=0))
```

<a id="sym-2108175"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 601 · function

```
__init__(self, rows, cols, device)
```

AST · строки 601–605

```
602 Вызывает super(LipschiztLinear, self).__init__()
603 Записывает в self.weight значение nn.Parameter(torch.zeros([rows, cols], device=device))
604 Записывает в self.bias значение nn.Parameter(torch.zeros([cols], device=device))
605 Записывает в self.c значение nn.Parameter(torch.zeros([1], device=device))
```

<a id="sym-2108176"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 607 · function

```
forward(self, x)
```

AST · строки 607–609

```
608 Записывает в scale значение torch.clamp(F.softplus(self.c) / torch.clamp(torch.sum(abs(self.weight), dim=0), min=1e-7), max=1.0)
609 Возвращает torch.matmul(x, scale[None] * self.weight) + self.bias
```

<a id="sym-2108177"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 613 · function

```
__init__(self, input_size, repeats)
```

AST · строки 613–616

```
614 Вызывает super(Tile, self).__init__()
615 Записывает в self.input_size значение input_size
616 Записывает в self.repeats значение repeats
```

<a id="sym-2108178"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 618 · function

```
forward(self, x)
```

AST · строки 618–619

```
619 Возвращает torch.tile(x, [1, self.repeats])
```

<a id="sym-2108179"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 624 · function

```
__init__(self, input_size, output_sizes, layers)
```

AST · строки 624–628

```
625 Вызывает super(Spread, self).__init__()
626 Записывает в self.input_size значение input_size
627 Записывает в self.output_sizes значение output_sizes
628 Записывает в self.layers значение nn.ModuleList(layers)
```

<a id="sym-2108180"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 630 · function

```
forward(self, x)
```

AST · строки 630–631

```
631 Возвращает torch.cat([layer(x) for layer in self.layers], dim=-1)
```

<a id="sym-2108181"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 636 · function

```
__init__(self, input_size, slice_offset, slice_size)
```

AST · строки 636–640

```
637 Вызывает super(Slice, self).__init__()
638 Записывает в self.input_size значение input_size
639 Записывает в self.slice_offset значение slice_offset
640 Записывает в self.slice_size значение slice_size
```

<a id="sym-2108182"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 642 · function

```
forward(self, x)
```

AST · строки 642–643

```
643 Возвращает x[:,self.slice_offset:self.slice_offset+self.slice_size]
```

<a id="sym-2108183"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 648 · function

```
__init__(self, input_output_size, sublayer)
```

AST · строки 648–651

```
649 Вызывает super(Residual, self).__init__()
650 Записывает в self.input_output_size значение input_output_size
651 Записывает в self.sublayer значение sublayer
```

<a id="sym-2108184"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 653 · function

```
forward(self, x)
```

AST · строки 653–654

```
654 Возвращает x + self.sublayer(x)
```

<a id="sym-2108185"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 659 · function

```
__init__(self, prefix_input_size, prefix_output_size, condition_input_size, condition_output_size, postfix_input_size, postfix_output_size, prefix_layer, condition_layer, postfix_layer)
```

AST · строки 659–673

```
664 Вызывает super(FiLM, self).__init__()
665 Записывает в self.prefix_input_size значение prefix_input_size
666 Записывает в self.prefix_output_size значение prefix_output_size
667 Записывает в self.condition_input_size значение condition_input_size
668 Записывает в self.condition_output_size значение condition_output_size
669 Записывает в self.postfix_input_size значение postfix_input_size
670 Записывает в self.postfix_output_size значение postfix_output_size
671 Записывает в self.prefix_layer значение prefix_layer
672 Записывает в self.condition_layer значение condition_layer
673 Записывает в self.postfix_layer значение postfix_layer
```

<a id="sym-2108186"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 675 · function

```
forward(self, x)
```

AST · строки 675–679

```
676 Записывает в prefix значение self.prefix_layer(x[:,:self.prefix_input_size])
677 Записывает в cond значение self.condition_layer(x[:,self.prefix_input_size:])
678 Возвращает self.postfix_layer( prefix * cond[:,:self.prefix_output_size] + cond[:,self.prefix_output_size:])
```

<a id="sym-2108187"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 688 · function

```
__init__(self, input_length, in_channels, out_channels, kernel_size, padding, padding_mode, sublayer, device)
```

AST · строки 688–698

```
689 Вызывает super(Conv1d, self).__init__()
690 Записывает в self.weight значение nn.Parameter(torch.zeros([out_channels, in_channels, kernel_size], device=device))
691 Записывает в self.bias значение nn.Parameter(torch.zeros([out_channels], device=device))
692 Записывает в self.input_length значение input_length
693 Записывает в self.in_channels значение in_channels
694 Записывает в self.out_channels значение out_channels
695 Записывает в self.kernel_size значение kernel_size
696 Записывает в self.padding значение padding
697 Записывает в self.padding_mode значение padding_mode
698 Записывает в self.sublayer значение sublayer
```

<a id="sym-2108188"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 700 · function

```
forward(self, x)
```

AST · строки 700–708

```
702 Записывает в batch_size значение x.shape[0]
704 Записывает в sublayer_out значение self.sublayer(x)
705 Записывает в x значение sublayer_out.reshape(batch_size, self.in_channels, self.input_length)
706 Записывает в padded_in значение F.pad(x, (self.padding, self.padding), mode=padding_modes[self.padding_mode])
708 Возвращает F.conv1d(padded_in, self.weight, self.bias).reshape(batch_size, -1)
```

<a id="sym-2108189"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 712 · function

```
__init__(self, in_height, in_width, in_channels, out_channels, kernel_size, stride, padding, padding_mode, sublayer, device)
```

AST · строки 712–724

```
713 Вызывает super(Conv2d, self).__init__()
714 Записывает в self.weight значение nn.Parameter(torch.zeros([out_channels, in_channels, kernel_size, kernel_size], device=device))
715 Записывает в self.bias значение nn.Parameter(torch.zeros([out_channels], device=device))
716 Записывает в self.in_height значение in_height
717 Записывает в self.in_width значение in_width
718 Записывает в self.in_channels значение in_channels
719 Записывает в self.out_channels значение out_channels
720 Записывает в self.kernel_size значение kernel_size
721 Записывает в self.stride значение stride
722 Записывает в self.padding значение padding
723 Записывает в self.padding_mode значение padding_mode
724 Записывает в self.sublayer значение sublayer
```

<a id="sym-2108190"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 726 · function

```
forward(self, x)
```

AST · строки 726–734

```
728 Записывает в batch_size значение x.shape[0]
730 Записывает в sublayer_out значение self.sublayer(x)
731 Записывает в x значение sublayer_out.reshape(batch_size, self.in_channels, self.in_height, self.in_width)
732 Записывает в padded_in значение F.pad(x, (self.padding, self.padding, self.padding, self.padding), mode=padding_modes[self.padding_mode])
734 Возвращает F.conv2d(padded_in, self.weight, self.bias, self.stride).reshape(batch_size, -1)
```

<a id="sym-2108191"></a>

## update_pytorch_module_from_nne_data

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 738 · function

```
update_pytorch_module_from_nne_data(module, nne_data)
```

AST · строки 738–861

```
740 В контексте — with torch.no_grad()
742   Если nne_data['Type'] == 'Linear'
743     Операция — assert isinstance(module, Linear)
744     Записывает в module.weight.data[:] значение torch.as_tensor(nne_data['Weights'])
745     Записывает в module.bias.data[:] значение torch.as_tensor(nne_data['Biases'])
747   Иначе, если nne_data['Type'] == 'CompressedLinear'
748     Операция — assert isinstance(module, CompressedLinear)
750     Записывает в weights значение nne_runtime_basic_cpu.decompress_weights( nne_data['Weights'], nne_data["WeightOffsets"], nne_data["WeightScales"])
755     Записывает в module.weight.data[:] значение torch.as_tensor(weights)
756     Записывает в module.bias.data[:] значение torch.as_tensor(nne_data['Biases'])
758   Иначе, если nne_data['Type'] in ['ReLU', 'ELU', 'TanH', 'Copy', 'GELU', 'Tile', 'Slice', 'Softmax']
759     Операция — pass
761   Иначе, если nne_data['Type'] in ['Normalize', 'Denormalize']
762     Операция — assert isinstance(module, (Normalize, Denormalize))
763     Записывает в module.mean.data[:] значение torch.as_tensor(nne_data['Mean'])
764     Записывает в module.std.data[:] значение torch.as_tensor(nne_data['Std'])
766   Иначе, если nne_data['Type'] == 'Sequence'
767     Операция — assert isinstance(module, nn.Sequential)
768     Цикл — for submodule, nne_sub in zip(module, nne_data['Layers'])
769       Вызывает update_pytorch_module_from_nne_data(submodule, nne_sub)
771   Иначе, если nne_data['Type'] == 'MemoryCell'
772     Операция — assert isinstance(module, MemoryCell)
773     Вызывает update_pytorch_module_from_nne_data(module.Wr, nne_data['RememberLayer'])
774     Вызывает update_pytorch_module_from_nne_data(module.Wp, nne_data['PassthroughLayer'])
775     Вызывает update_pytorch_module_from_nne_data(module.Wn, nne_data['MemoryUpdateLayer'])
776     Вызывает update_pytorch_module_from_nne_data(module.Wz, nne_data['OutputInputUpdateLayer'])
777     Вызывает update_pytorch_module_from_nne_data(module.Wy, nne_data['OutputMemoryUpdateLayer'])
779   Иначе, если nne_data['Type'] in ['Concat', 'Spread']
780     Операция — assert isinstance(module, (Concat, Spread))
781     Цикл — for mod_sub, nne_sub in zip(module.layers, nne_data['Layers'])
782       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
784   Иначе, если nne_data['Type'] in ['Array', 'Residual']
785     Операция — assert isinstance(module, (Array, Residual))
786     Вызывает update_pytorch_module_from_nne_data(module.sublayer, nne_data['SubLayer'])
788   Иначе, если nne_data['Type'] == 'AggregateSet'
789     Операция — assert isinstance(module, AggregateSet)
790     Вызывает update_pytorch_module_from_nne_data(module.sublayer, nne_data['SubLayer'])
791     Вызывает update_pytorch_module_from_nne_data(module.query_layer, nne_data['QueryLayer'])
792     Вызывает update_pytorch_module_from_nne_data(module.key_layer, nne_data['KeyLayer'])
793     Вызывает update_pytorch_module_from_nne_data(module.value_layer, nne_data['ValueLayer'])
795   Иначе, если nne_data['Type'] == 'AggregateOrExclusive'
796     Операция — assert isinstance(module, AggregateOrExclusive)
797     Цикл — for mod_sub, nne_sub in zip(module.sublayers, nne_data['SubLayers'])
798       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
799     Цикл — for mod_sub, nne_sub in zip(module.encoders, nne_data['Encoders'])
800       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
802   Иначе, если nne_data['Type'] == 'AggregateOrInclusive'
803     Операция — assert isinstance(module, AggregateOrInclusive)
804     Цикл — for mod_sub, nne_sub in zip(module.sublayers, nne_data['SubLayers'])
805       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
806     Цикл — for mod_sub, nne_sub in zip(module.query_layers, nne_data['QueryLayers'])
807       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
808     Цикл — for mod_sub, nne_sub in zip(module.value_layers, nne_data['KeyLayers'])
809       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
810     Цикл — for mod_sub, nne_sub in zip(module.value_layers, nne_data['ValueLayers'])
811       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
813   Иначе, если nne_data['Type'] == 'Clamp'
814     Операция — assert isinstance(module, Clamp)
815     Записывает в module.min_values.data[:] значение torch.as_tensor(nne_data['MinValues'])
816     Записывает в module.max_values.data[:] значение torch.as_tensor(nne_data['MaxValues'])
818   Иначе, если nne_data['Type'] == 'SparseMixtureOfExperts'
819     Операция — assert isinstance(module, SparseMixtureOfExperts)
820     Вызывает update_pytorch_module_from_nne_data(module.gating_layer, nne_data['GatingLayer'])
821     Цикл — for mod_sub, nne_sub in zip(module.sublayers, nne_data['SubLayers'])
822       Вызывает update_pytorch_module_from_nne_data(mod_sub, nne_sub)
824   Иначе, если nne_data['Type'] == 'LayerNorm'
825     Операция — assert isinstance(module, LayerNorm)
826     Записывает в module.offset.data[:] значение torch.as_tensor(nne_data['Offset'])
827     Записывает в module.scale.data[:] значение torch.as_tensor(nne_data['Scale'])
828     Записывает в module.epsilon значение nne_data['Epsilon']
830   Иначе, если nne_data['Type'] == 'LipschiztLinear'
831     Операция — assert isinstance(module, LipschiztLinear)
832     Записывает в module.weight.data[:] значение torch.as_tensor(nne_data['Weights'])
833     Записывает в module.bias.data[:] значение torch.as_tensor(nne_data['Biases'])
834     Записывает в module.c.data[:] значение torch.as_tensor(_lipschizt_init(nne_data['Weights']))
836   Иначе, если nne_data['Type'] == 'FiLM'
837     Операция — assert isinstance(module, FiLM)
838     Вызывает update_pytorch_module_from_nne_data(module.prefix_layer, nne_data['PrefixLayer'])
839     Вызывает update_pytorch_module_from_nne_data(module.condition_layer, nne_data['ConditionLayer'])
840     Вызывает update_pytorch_module_from_nne_data(module.postfix_layer, nne_data['PostfixLayer'])
842   Иначе, если nne_data['Type'] == 'GRUCell'
843     Операция — assert isinstance(module, GRUCell)
844     Вызывает update_pytorch_module_from_nne_data(module.Wr, nne_data['RememberLayer'])
845     Вызывает update_pytorch_module_from_nne_data(module.Wz, nne_data['UpdateLayer'])
846     Вызывает update_pytorch_module_from_nne_data(module.Wh, nne_data['ActivationLayer'])
848   Иначе, если nne_data['Type'] == 'Conv1d'
849     Операция — assert isinstance(module, Conv1d)
850     Записывает в module.weight.data[:] значение torch.as_tensor(nne_data['Weights'])
851     Записывает в module.bias.data[:] значение torch.as_tensor(nne_data['Biases'])
852     Вызывает update_pytorch_module_from_nne_data(module.sublayer, nne_data['SubLayer'])
854   Иначе, если nne_data['Type'] == 'Conv2d'
855     Операция — assert isinstance(module, Conv2d)
856     Записывает в module.weight.data[:] значение torch.as_tensor(nne_data['Weights'])
857     Записывает в module.bias.data[:] значение torch.as_tensor(nne_data['Biases'])
858     Вызывает update_pytorch_module_from_nne_data(module.sublayer, nne_data['SubLayer'])
860   Иначе
861     Выбрасывает исключение — raise Exception('Unknown Layer Type "%s"' % nne_data['Type'])
```

<a id="sym-2108192"></a>

## create_pytorch_module_from_nne_data

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 864 · function

```
create_pytorch_module_from_nne_data(nne_data, device)
```

AST · строки 864–1020

```
866 Если nne_data['Type'] == 'Linear'
867   Записывает в module значение Linear(nne_data['Weights'].shape[0], nne_data['Weights'].shape[1], device=device)
869 Иначе, если nne_data['Type'] == 'CompressedLinear'
870   Записывает в module значение CompressedLinear(nne_data['Weights'].shape[0], nne_data['Weights'].shape[1], device=device)
872 Иначе, если nne_data['Type'] == 'ReLU'
872   Записывает в module значение ReLU(nne_data['Size'])
873 Иначе, если nne_data['Type'] == 'ELU'
873   Записывает в module значение ELU(nne_data['Size'])
874 Иначе, если nne_data['Type'] == 'TanH'
874   Записывает в module значение TanH(nne_data['Size'])
875 Иначе, если nne_data['Type'] == 'Softmax'
875   Записывает в module значение Softmax(nne_data['Size'])
876 Иначе, если nne_data['Type'] == 'Copy'
876   Записывает в module значение Copy(nne_data['Size'])
877 Иначе, если nne_data['Type'] == 'Tile'
877   Записывает в module значение Tile(nne_data['InputSize'], nne_data['Repeats'])
878 Иначе, если nne_data['Type'] == 'Slice'
878   Записывает в module значение Slice(nne_data['InputSize'], nne_data['SliceOffset'], nne_data['SliceSize'])
879 Иначе, если nne_data['Type'] == 'GELU'
879   Записывает в module значение GELU(nne_data['Size'])
880 Иначе, если nne_data['Type'] == 'Normalize'
880   Записывает в module значение Normalize(len(nne_data['Mean']), device=device)
881 Иначе, если nne_data['Type'] == 'Denormalize'
881   Записывает в module значение Denormalize(len(nne_data['Mean']), device=device)
883 Иначе, если nne_data['Type'] == 'Sequence'
884   Записывает в module значение nn.Sequential(*[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['Layers']])
886 Иначе, если nne_data['Type'] == 'MemoryCell'
887   Записывает в module значение MemoryCell( input_size=nne_data['InputSize'], output_size=nne_data['OutputSize'], memory_size=nne_data['MemorySize'], remember_layer=create_pytorch_module_from_nne_data(nne_data['RememberLayer'], device=device), passthrough_layer=create_pytorch_module_from_nne_data(nne_data['PassthroughLayer'], device=device), memory_update_layer=create_pytorch_module_from_nne_data(nne_data['MemoryUpdateLayer'], device=device), output_input_update_layer=create_pytorch_module_from_nne_data(nne_data['OutputInputUpdateLayer'], device=device), output_memory_update_layer=create_pytorch_module_from_nne_data(nne_data['OutputMemoryUpdateLayer'], device=device))
897 Иначе, если nne_data['Type'] == 'Concat'
898   Записывает в module значение Concat( input_sizes=nne_data['InputSizes'], output_sizes=nne_data['OutputSizes'], layers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['Layers']])
903 Иначе, если nne_data['Type'] == 'Array'
904   Записывает в module значение Array( element_num=nne_data['ElementNum'], element_input_size=nne_data['ElementInputSize'], element_output_size=nne_data['ElementOutputSize'], sublayer=create_pytorch_module_from_nne_data(nne_data['SubLayer'], device=device))
910 Иначе, если nne_data['Type'] == 'AggregateSet'
911   Записывает в module значение AggregateSet( max_element_num=nne_data['MaxElementNum'], element_input_size=nne_data['ElementInputSize'], element_output_size=nne_data['ElementOutputSize'], output_encoding_size=nne_data['OutputEncodingSize'], attention_encoding_size=nne_data['AttentionEncodingSize'], attention_head_num=nne_data['AttentionHeadNum'], sublayer=create_pytorch_module_from_nne_data(nne_data['SubLayer'], device=device), query_layer=create_pytorch_module_from_nne_data(nne_data['QueryLayer'], device=device), key_layer=create_pytorch_module_from_nne_data(nne_data['KeyLayer'], device=device), value_layer=create_pytorch_module_from_nne_data(nne_data['ValueLayer'], device=device), device=device)
924 Иначе, если nne_data['Type'] == 'AggregateOrExclusive'
925   Записывает в module значение AggregateOrExclusive( output_encoding_size=nne_data['OutputEncodingSize'], sublayer_input_sizes=nne_data['SubLayerInputSizes'], sublayer_output_sizes=nne_data['SubLayerOutputSizes'], sublayers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['SubLayers']], encoders=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['Encoders']])
932 Иначе, если nne_data['Type'] == 'AggregateOrInclusive'
933   Записывает в module значение AggregateOrInclusive( output_encoding_size=nne_data['OutputEncodingSize'], attention_encoding_size=nne_data['AttentionEncodingSize'], attention_head_num=nne_data['AttentionHeadNum'], sublayer_input_sizes=nne_data['SubLayerInputSizes'], sublayer_output_sizes=nne_data['SubLayerOutputSizes'], sublayers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['SubLayers']], query_layers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['QueryLayers']], key_layers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['KeyLayers']], value_layers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['ValueLayers']], device=device)
945 Иначе, если nne_data['Type'] == 'Clamp'
945   Записывает в module значение Clamp(len(nne_data['MinValues']), device=device)
947 Иначе, если nne_data['Type'] == 'SparseMixtureOfExperts'
948   Записывает в module значение SparseMixtureOfExperts( input_size=nne_data['InputSize'], output_size=nne_data['OutputSize'], gating_layer=create_pytorch_module_from_nne_data(nne_data['GatingLayer'], device=device), sublayers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['SubLayers']], device=device)
955 Иначе, если nne_data['Type'] == 'LayerNorm'
955   Записывает в module значение LayerNorm(len(nne_data['Offset']), device=device)
957 Иначе, если nne_data['Type'] == 'LipschiztLinear'
958   Записывает в module значение LipschiztLinear(nne_data['Weights'].shape[0], nne_data['Weights'].shape[1], device=device)
960 Иначе, если nne_data['Type'] == 'Spread'
961   Записывает в module значение Spread( input_size=nne_data['InputSize'], output_sizes=nne_data['OutputSizes'], layers=[create_pytorch_module_from_nne_data(l, device=device) for l in nne_data['Layers']])
966 Иначе, если nne_data['Type'] == 'Residual'
967   Записывает в module значение Residual( input_output_size=nne_data['InputOutputSize'], sublayer=create_pytorch_module_from_nne_data(nne_data['SubLayer'], device=device))
971 Иначе, если nne_data['Type'] == 'FiLM'
972   Записывает в module значение FiLM( prefix_input_size=nne_data['PrefixInputSize'], prefix_output_size=nne_data['PrefixOutputSize'], condition_input_size=nne_data['ConditionInputSize'], condition_output_size=nne_data['ConditionOutputSize'], postfix_input_size=nne_data['PostfixInputSize'], postfix_output_size=nne_data['PostfixOutputSize'], prefix_layer=create_pytorch_module_from_nne_data(nne_data['PrefixLayer'], device=device), condition_layer=create_pytorch_module_from_nne_data(nne_data['ConditionLayer'], device=device), postfix_layer=create_pytorch_module_from_nne_data(nne_data['PostfixLayer'], device=device))
983 Иначе, если nne_data['Type'] == 'GRUCell'
984   Записывает в module значение GRUCell( input_size=nne_data['InputSize'], output_size=nne_data['OutputSize'], remember_layer=create_pytorch_module_from_nne_data(nne_data['RememberLayer'], device=device), update_layer=create_pytorch_module_from_nne_data(nne_data['UpdateLayer'], device=device), activation_layer=create_pytorch_module_from_nne_data(nne_data['ActivationLayer'], device=device))
991 Иначе, если nne_data['Type'] == 'Conv1d'
992   Записывает в module значение Conv1d( input_length=nne_data['InputLength'], in_channels=nne_data['InChannels'], out_channels=nne_data['OutChannels'], kernel_size=nne_data['KernelSize'], padding=nne_data['Padding'], padding_mode=nne_data['PaddingMode'], sublayer=create_pytorch_module_from_nne_data(nne_data['SubLayer'], device=device), device=device)
1002 Иначе, если nne_data['Type'] == 'Conv2d'
1003   Записывает в module значение Conv2d( in_height=nne_data['InputHeight'], in_width=nne_data['InputWidth'], in_channels=nne_data['InChannels'], out_channels=nne_data['OutChannels'], kernel_size=nne_data['KernelSize'], stride=nne_data['Stride'], padding=nne_data['Padding'], padding_mode=nne_data['PaddingMode'], sublayer=create_pytorch_module_from_nne_data(nne_data['SubLayer'], device=device), device=device)
1015 Иначе
1016   Выбрасывает исключение — raise Exception('Unknown Layer Type "%s"' % nne_data['Type'])
1018 Вызывает update_pytorch_module_from_nne_data(module, nne_data)
1020 Возвращает module
```

<a id="sym-2108193"></a>

## get_nne_data_from_pytorch_module

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 1023 · function

```
get_nne_data_from_pytorch_module(module)
```

AST · строки 1023–1248

```
1025 В контексте — with torch.no_grad()
1027   Если isinstance(module, ReLU)
1027     Возвращает { 'Type': 'ReLU', 'Size': module.size }
1028   Иначе, если isinstance(module, ELU)
1028     Возвращает { 'Type': 'ELU', 'Size': module.size }
1029   Иначе, если isinstance(module, TanH)
1029     Возвращает { 'Type': 'TanH', 'Size': module.size }
1030   Иначе, если isinstance(module, Softmax)
1030     Возвращает { 'Type': 'Softmax', 'Size': module.size }
1031   Иначе, если isinstance(module, Copy)
1031     Возвращает { 'Type': 'Copy', 'Size': module.size }
1032   Иначе, если isinstance(module, Tile)
1032     Возвращает { 'Type': 'Tile', 'InputSize': module.input_size, 'Repeats': module.repeats }
1033   Иначе, если isinstance(module, Slice)
1033     Возвращает { 'Type': 'Slice', 'InputSize': module.input_size, 'SliceOffset': module.slice_offset, 'SliceSize': module.slice_size }
1034   Иначе, если isinstance(module, GELU)
1034     Возвращает { 'Type': 'GELU', 'Size': module.size }
1036   Иначе, если isinstance(module, Normalize)
1037     Возвращает { 'Type': 'Normalize', 'Mean': module.mean.cpu().detach().numpy().astype(np.float32), 'Std': module.std.cpu().detach().numpy().astype(np.float32) }
1043   Иначе, если isinstance(module, Denormalize)
1044     Возвращает { 'Type': 'Denormalize', 'Mean': module.mean.cpu().detach().numpy().astype(np.float32), 'Std': module.std.cpu().detach().numpy().astype(np.float32) }
1050   Иначе, если isinstance(module, Linear)
1051     Возвращает { 'Type': 'Linear', 'Weights': module.weight.cpu().detach().numpy().astype(np.float32), 'Biases': module.bias.cpu().detach().numpy().astype(np.float32) }
1057   Иначе, если isinstance(module, CompressedLinear)
1059     Записывает в weights значение module.weight.cpu().detach().numpy().astype(np.float32)
1060     Записывает в biases значение module.bias.cpu().detach().numpy().astype(np.float32)
1062     Записывает в compressed, offsets, scales значение nne_runtime_basic_cpu.compress_weights(weights)
1064     Возвращает { 'Type': 'CompressedLinear', 'WeightOffsets': offsets, 'WeightScales': scales, 'Biases': biases, 'Weights':compressed }
1072   Иначе, если isinstance(module, nn.Sequential)
1073     Возвращает { 'Type': 'Sequence', 'Layers': [get_nne_data_from_pytorch_module(l) for l in module] }
1078   Иначе, если isinstance(module, MemoryCell)
1079     Возвращает { 'Type': 'MemoryCell', 'InputSize': module.input_size, 'OutputSize': module.output_size, 'MemorySize': module.memory_size, 'RememberLayer': get_nne_data_from_pytorch_module(module.Wr), 'PassthroughLayer': get_nne_data_from_pytorch_module(module.Wp), 'MemoryUpdateLayer': get_nne_data_from_pytorch_module(module.Wn), 'OutputInputUpdateLayer': get_nne_data_from_pytorch_module(module.Wz), 'OutputMemoryUpdateLayer': get_nne_data_from_pytorch_module(module.Wy), }
1091   Иначе, если isinstance(module, Concat)
1092     Возвращает { 'Type': 'Concat', 'InputSizes': module.input_sizes, 'OutputSizes': module.output_sizes, 'Layers': [get_nne_data_from_pytorch_module(l) for l in module.layers], }
1099   Иначе, если isinstance(module, Array)
1100     Возвращает { 'Type': 'Array', 'ElementNum': module.element_num, 'ElementInputSize': module.element_input_size, 'ElementOutputSize': module.element_output_size, 'SubLayer': get_nne_data_from_pytorch_module(module.sublayer), }
1108   Иначе, если isinstance(module, AggregateSet)
1109     Возвращает { 'Type': 'AggregateSet', 'MaxElementNum': module.max_element_num, 'ElementInputSize': module.element_input_size, 'ElementOutputSize': module.element_output_size, 'OutputEncodingSize': module.output_encoding_size, 'AttentionEncodingSize': module.attention_encoding_size, 'AttentionHeadNum': module.attention_head_num, 'SubLayer': get_nne_data_from_pytorch_module(module.sublayer), 'QueryLayer': get_nne_data_from_pytorch_module(module.query_layer), 'KeyLayer': get_nne_data_from_pytorch_module(module.key_layer), 'ValueLayer': get_nne_data_from_pytorch_module(module.value_layer), }
1123   Иначе, если isinstance(module, AggregateOrExclusive)
1124     Возвращает { 'Type': 'AggregateOrExclusive', 'OutputEncodingSize': module.output_encoding_size, 'SubLayerInputSizes': module.sublayer_input_sizes, 'SubLayerOutputSizes': module.sublayer_output_sizes, 'SubLayers': [get_nne_data_from_pytorch_module(l) for l in module.sublayers], 'Encoders': [get_nne_data_from_pytorch_module(l) for l in module.encoders], }
1133   Иначе, если isinstance(module, AggregateOrInclusive)
1134     Возвращает { 'Type': 'AggregateOrInclusive', 'OutputEncodingSize': module.output_encoding_size, 'AttentionEncodingSize': module.attention_encoding_size, 'AttentionHeadNum': module.attention_head_num, 'SubLayerInputSizes': module.sublayer_input_sizes, 'SubLayerOutputSizes': module.sublayer_output_sizes, 'SubLayers': [get_nne_data_from_pytorch_module(l) for l in module.sublayers], 'QueryLayers': [get_nne_data_from_pytorch_module(l) for l in module.query_layers], 'KeyLayers': [get_nne_data_from_pytorch_module(l) for l in module.key_layers], 'ValueLayers': [get_nne_data_from_pytorch_module(l) for l in module.value_layers], }
1147   Иначе, если isinstance(module, Clamp)
1148     Возвращает { 'Type': 'Clamp', 'MinValues': module.min_values.cpu().detach().numpy().astype(np.float32), 'MaxValues': module.max_values.cpu().detach().numpy().astype(np.float32) }
1154   Иначе, если isinstance(module, SparseMixtureOfExperts)
1155     Возвращает { 'Type': 'SparseMixtureOfExperts', 'InputSize': module.input_size, 'OutputSize': module.output_size, 'GatingLayer': get_nne_data_from_pytorch_module(module.gating_layer), 'SubLayers': [get_nne_data_from_pytorch_module(l) for l in module.sublayers] }
1163   Иначе, если isinstance(module, LayerNorm)
1164     Возвращает { 'Type': 'LayerNorm', 'Offset': module.offset.cpu().detach().numpy().astype(np.float32), 'Scale': module.scale.cpu().detach().numpy().astype(np.float32), 'Epsilon': module.epsilon, }
1171   Иначе, если isinstance(module, LipschiztLinear)
1172     Возвращает { 'Type': 'LipschiztLinear', 'Weights': _lipschizt_normalize(module.c.cpu().detach().numpy().astype(np.float32), module.weight.cpu().detach().numpy().astype(np.float32)), 'Biases': module.bias.cpu().detach().numpy().astype(np.float32) }
1178   Иначе, если isinstance(module, Spread)
1179     Возвращает { 'Type': 'Spread', 'InputSize': module.input_size, 'OutputSizes': module.output_sizes, 'Layers': [get_nne_data_from_pytorch_module(l) for l in module.layers], }
1186   Иначе, если isinstance(module, Residual)
1187     Возвращает { 'Type': 'Residual', 'InputOutputSize': module.input_output_size, 'SubLayer': get_nne_data_from_pytorch_module(module.sublayer), }
1193   Иначе, если isinstance(module, FiLM)
1194     Возвращает { 'Type': 'FiLM', 'PrefixInputSize': module.prefix_input_size, 'PrefixOutputSize': module.prefix_output_size, 'ConditionInputSize': module.condition_input_size, 'ConditionOutputSize': module.condition_output_size, 'PostfixInputSize': module.postfix_input_size, 'PostfixOutputSize': module.postfix_output_size, 'PrefixLayer': get_nne_data_from_pytorch_module(module.prefix_layer), 'ConditionLayer': get_nne_data_from_pytorch_module(module.condition_layer), 'PostfixLayer': get_nne_data_from_pytorch_module(module.postfix_layer), }
1207   Иначе, если isinstance(module, GRUCell)
1208     Возвращает { 'Type': 'GRUCell', 'InputSize': module.input_size, 'OutputSize': module.output_size, 'RememberLayer': get_nne_data_from_pytorch_module(module.Wr), 'UpdateLayer': get_nne_data_from_pytorch_module(module.Wz), 'ActivationLayer': get_nne_data_from_pytorch_module(module.Wh), }
1217   Иначе, если isinstance(module, Conv1d)
1218     Возвращает { 'Type': 'Conv1d', 'Weights': module.weight.cpu().detach().numpy().astype(np.float32), 'Biases': module.bias.cpu().detach().numpy().astype(np.float32), "InputLength": module.input_length, "InChannels": module.in_channels, "OutChannels": module.out_channels, "KernelSize": module.kernel_size, "Padding": module.padding, "PaddingMode": module.padding_mode, 'SubLayer': get_nne_data_from_pytorch_module(module.sublayer), }
1231   Иначе, если isinstance(module, Conv2d)
1232     Возвращает { 'Type': 'Conv2d', 'Weights': module.weight.cpu().detach().numpy().astype(np.float32), 'Biases': module.bias.cpu().detach().numpy().astype(np.float32), "InputHeight": module.in_height, "InputWidth": module.in_width, "InChannels": module.in_channels, "OutChannels": module.out_channels, "KernelSize": module.kernel_size, "Stride": module.stride, "Padding": module.padding, "PaddingMode": module.padding_mode, 'SubLayer': get_nne_data_from_pytorch_module(module.sublayer), }
1247   Иначе
1248     Выбрасывает исключение — raise Exception('Unknown Module Type "%s"' % module.__class__.__name__)
```

<a id="sym-2108194"></a>

## __init__

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 1255 · function

```
__init__(self, device)
```

AST · строки 1255–1258

```
1256 Вызывает super(NeuralNetwork, self).__init__()
1257 Записывает в self.model значение None
1258 Записывает в self.device значение device
```

<a id="sym-2108195"></a>

## forward

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 1260 · function

```
forward(self, x)
```

AST · строки 1260–1261

```
1261 Возвращает self.model(x)
```

<a id="sym-2108196"></a>

## get_filedata_size

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 1263 · function

```
get_filedata_size(self)
```

AST · строки 1263–1264

```
1264 Возвращает nne_runtime_basic_cpu.serialization_size_model(0, get_nne_data_from_pytorch_module(self.model))
```

<a id="sym-2108197"></a>

## save_to_filedata

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 1266 · function

```
save_to_filedata(self, data)
```

AST · строки 1266–1270

```
1267 Записывает в nne_layers значение get_nne_data_from_pytorch_module(self.model)
1268 Операция — assert len(data) == nne_runtime_basic_cpu.serialization_size_model(0, nne_layers)
1269 Записывает в offset значение nne_runtime_basic_cpu.serialization_save_model(0, nne_layers, data)
1270 Операция — assert offset == len(data)
```

<a id="sym-2108198"></a>

## load_from_filedata

Plugins/Experimental/NNERuntimeBasicCpu/Content/Python/nne_runtime_basic_cpu_pytorch.py, строка 1272 · function

```
load_from_filedata(self, data)
```

AST · строки 1272–1278

```
1273 Записывает в offset, nne_layers значение nne_runtime_basic_cpu.serialization_load_model(0, data)
1274 Операция — assert len(data) == offset
1275 Операция — assert len(data) == nne_runtime_basic_cpu.serialization_size_model(0, nne_layers)
1276 Если self.model is None
1277   Записывает в self.model значение create_pytorch_module_from_nne_data(nne_layers, device=self.device)
1278 Вызывает update_pytorch_module_from_nne_data(self.model, nne_layers)
```

<a id="sym-2108199"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_parse_plugin_reqs.py, строка 16 · function

```
None __init__(self, remove_hashes: bool = True)
```

AST · строки 16–17

```
17 Записывает в self.remove_hashes значение remove_hashes
```

<a id="sym-2108200"></a>

## dumps_name_ver

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_parse_plugin_reqs.py, строка 19 · function

```
str dumps_name_ver(self, req: InstallRequirement)
```

AST · строки 19–20

```
20 Возвращает req.dumps_name() + req.dumps_extras() + req.dumps_specifier()
```

<a id="sym-2108201"></a>

## dumps_req

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_parse_plugin_reqs.py, строка 22 · function

```
str dumps_req(self, req: InstallRequirement, line_comment: str = None, ignore_line: bool = False)
```

AST · строки 22–40

```
23 Если self.remove_hashes
25   Записывает в dump_req значение copy.deepcopy(req)
26   Записывает в dump_req.hash_options значение []
27   Записывает в dump_req_str значение dump_req.dumps()
28 Иначе
30   Записывает в dump_req_str значение req.requirement_line.dumps()
32 Записывает в suffix значение ''
33 Если line_comment
34   Записывает в suffix значение f' # {line_comment}'
36 Записывает в prefix значение ''
37 Если ignore_line
38   Записывает в prefix значение '# '
40 Возвращает f'{prefix}{dump_req_str}{suffix}'
```

<a id="sym-2108202"></a>

## write_need_install

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_parse_plugin_reqs.py, строка 43 · function

```
write_need_install(in_reqs_file: str, needs_install_file: str, disable_hashes: bool)
```

AST · строки 43–96

```
44 Записывает в workset значение pkg_resources.working_set
45 Записывает в reqfile значение RequirementsFile.from_file(in_reqs_file)
48 Записывает в req_writer значение RequirementsWriter(remove_hashes=disable_hashes)
51 Записывает в pip_sitepaths значение [Path(p) for p in site.getsitepackages([sys.prefix])]
53 Записывает в out_reqs значение list[str]()
54 Цикл — for inst_req in reqfile.requirements
55   Если not inst_req.match_marker(inst_req.extras)
56     Вызывает logging.debug(f'Dropped requirement (condition false): {inst_req.dumps()}')
57     Переходит к следующей итерации — continue
59   Если isinstance(inst_req, EditableRequirement)
60     Вызывает logging.warning(f'Editable requirements not allowed: {inst_req.dumps()}')
61     Переходит к следующей итерации — continue
63   Записывает в requirement значение inst_req.req
64   Если requirement is None
65     Переходит к следующей итерации — continue
69   Записывает в dist значение workset.find(pkg_resources.Requirement.parse(requirement.name))
70   Если dist is not None
71     Записывает в dist_path значение Path(dist.location)
72     Записывает в bCanUpdate значение dist_path in pip_sitepaths
73     Записывает в found_label значение f'{dist}[{dist.location}]'
74     Если dist.version in requirement.specifier
75       Если requirement.url is not None
76         Вызывает logging.warning(f'Skipping matched url version: {req_writer.dumps_name_ver(inst_req)} (If incorrect: remove installed package or reinstall manually)')
77         Вызывает out_reqs.append(req_writer.dumps_req(inst_req, line_comment=f'[pkg:ignore]: {found_label}', ignore_line=True))
78       Иначе
80         Вызывает logging.debug(f'Found matching installed version: {dist} <=> {req_writer.dumps_name_ver(inst_req)}')
81         Вызывает out_reqs.append(req_writer.dumps_req(inst_req, line_comment=f'[pkg:check]: {found_label}', ignore_line=False))
82     Иначе, если not bCanUpdate
83       Вызывает logging.error(f'Found incompatible non-pip version (cannot update): {dist}[{dist.location}] not in {req_writer.dumps_name_ver(inst_req)}')
84       Вызывает out_reqs.append(req_writer.dumps_req(inst_req, line_comment=f'[pkg:ignore]: {found_label}', ignore_line=True))
85     Иначе
86       Вызывает logging.debug(f'Found incompatible version (updating): {dist}[{dist.location}] not in {req_writer.dumps_name_ver(inst_req)}')
87       Вызывает out_reqs.append(req_writer.dumps_req(inst_req, line_comment=f'[pkg:update]: {found_label}', ignore_line=False))
88   Иначе
89     Вызывает out_reqs.append(req_writer.dumps_req(inst_req, line_comment=f'[pkg:install]', ignore_line=False))
92 Цикл — for invalid_req in reqfile.invalid_lines
93   Вызывает logging.warning(f'{invalid_req.dumps()}')
95 В контексте — with open(needs_install_file, "wt") as f
96   Вызывает f.write('\n'.join(out_reqs))
```

<a id="sym-2108203"></a>

## _short_name

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 13 · function

```
Union[str,None] _short_name(name: str)
```

AST · строки 13–15

```
14 Записывает в match значение re.match('\((.+)\)', name)
15 Возвращает match.group(1) if match is not None else None
```

<a id="sym-2108204"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 17 · function

```
None __init__(self, name: str, group: bool = False, alt_names: list[str] = [])
```

AST · строки 17–21

```
18 Записывает в self.name значение name
19 Записывает в self.short_name значение LicenseType._short_name(name)
20 Записывает в self.alt_names значение [x.casefold() for x in [self.name,self.short_name,*alt_names] if x is not None]
21 Записывает в self.group значение group
```

<a id="sym-2108205"></a>

## __eq__

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 23 · function

```
bool __eq__(self, __value: 'LicenseType')
```

AST · строки 23–24

```
24 Возвращает isinstance(__value, LicenseType) and (self.name == __value.name)
```

<a id="sym-2108206"></a>

## __str__

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 26 · function

```
str __str__(self)
```

AST · строки 26–27

```
27 Возвращает self.name
```

<a id="sym-2108207"></a>

## classifier_str

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 29 · function

```
str classifier_str(self)
```

AST · строки 29–30

```
30 Возвращает ' :: '.join(['License', self.name])
```

<a id="sym-2108208"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 33 · function

```
None __init__(self, name: str, alt_names: list[str] = list[str]())
```

AST · строки 33–34

```
34 Вызывает super(OSILicenseType, self).__init__(name, group=False, alt_names=alt_names)
```

<a id="sym-2108209"></a>

## classifier_str

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 36 · function

```
str classifier_str(self)
```

AST · строки 36–37

```
37 Возвращает ' :: '.join(['License', 'OSI Approved', self.name])
```

<a id="sym-2108210"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 128 · function

```
None __init__(self)
```

AST · строки 128–129

```
129 Записывает в self.classifier_map значение {x.classifier_str(): x for x in self._licenses}
```

<a id="sym-2108211"></a>

## find_from_classifier

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 131 · function

```
Union[LicenseType,None] find_from_classifier(self, classifier: str)
```

AST · строки 131–132

```
132 Возвращает self.classifier_map.get(classifier)
```

<a id="sym-2108212"></a>

## find_from_license

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 134 · function

```
Union[LicenseType,None] find_from_license(self, license_line: str)
```

AST · строки 134–139

```
135 Цикл — for lt in self._licenses
136   Цикл — for an in lt.alt_names
137     Если an in license_line.casefold()
138       Возвращает lt
139 Возвращает None
```

<a id="sym-2108213"></a>

## get_metadata_line

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 142 · function

```
Union[str,None] get_metadata_line(line: str, metadata_prefix: str)
```

AST · строки 142–145

```
143 Если not line.startswith(metadata_prefix)
144   Возвращает None
145 Возвращает line[len(metadata_prefix)+1:].strip()
```

<a id="sym-2108214"></a>

## get_license_str

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 148 · function

```
str get_license_str(license_classifier_list: list[LicenseType], license_line_list: list[LicenseType])
```

AST · строки 148–164

```
149 Записывает в list_sep значение ', '
151 Записывает в license_str значение list_sep.join([str(l) for l in license_classifier_list if not l.group])
154 Если not license_str
155   Записывает в license_str значение list_sep.join([str(l) for l in license_line_list])
158 Если not license_str
159   Записывает в license_str значение list_sep.join([str(l) for l in license_classifier_list])
162 Если not license_str
163   Записывает в license_str значение 'Unknown'
164 Возвращает license_str
```

<a id="sym-2108215"></a>

## print_license_table

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 167 · function

```
print_license_table(package_licenses: dict[str,tuple[str,str]])
```

AST · строки 167–178

```
168 Записывает в pkg_header значение 'Package'
169 Записывает в ver_header значение 'Version'
170 Записывает в lic_header значение 'License'
172 Записывает в pkg_len значение max(len(pkg_header), max([len(k) for k in package_licenses.keys()]))
173 Записывает в ver_len значение max(len(ver_header), max([len(v[0]) for v in package_licenses.values()]))
175 Вызывает logging.info(f'{pkg_header:<{pkg_len}} | {ver_header:<{ver_len}} | {lic_header}')
176 Вызывает logging.info(f'{"":-<{pkg_len}}-|-{"":-<{ver_len}}-|-{"":-<{len(lic_header)}}')
177 Цикл — for k,v in package_licenses.items()
178   Вызывает logging.info(f'{k:<{pkg_len}} | {v[0]:<{ver_len}} | {v[1]}')
```

<a id="sym-2108216"></a>

## check_installed_licenses

Plugins/Experimental/PythonScriptPlugin/Content/Python/PipInstallUtils/ue-pipinstall-utils/src/ue_py_license_check.py, строка 181 · function

```
check_installed_licenses()
```

AST · строки 181–218

```
182 Записывает в workset значение pkg_resources.working_set
184 Записывает в license_map значение LicenseClassifierMap()
186 Записывает в package_licenses значение dict[str,str]()
187 Цикл — for dist in workset
188   Если not dist.has_metadata('METADATA')
189     Переходит к следующей итерации — continue
191   Записывает в license_classifier_list значение list[LicenseType]()
192   Записывает в license_line_list значение list[LicenseType]()
193   Цикл — for line in dist.get_metadata_lines('METADATA')
194     Записывает в classifier значение get_metadata_line(line, 'Classifier:')
195     Если classifier is not None
196       Записывает в license_type значение license_map.find_from_classifier(classifier)
197       Если license_type is None
198         Переходит к следующей итерации — continue
200       Вызывает logging.debug(f'{dist.key} v{dist.version}: Classifier: {license_type.classifier_str()}')
201       Вызывает license_classifier_list.append(license_type)
202       Переходит к следующей итерации — continue
204     Записывает в license_line значение get_metadata_line(line, 'License:')
205     Если license_line is not None
206       Записывает в license_type значение license_map.find_from_license(license_line)
207       Если license_type is None
208         Переходит к следующей итерации — continue
210       Вызывает logging.debug(f'{dist.key} v{dist.version}: License: {license_type}')
211       Вызывает license_line_list.append(license_type)
212       Переходит к следующей итерации — continue
214   Записывает в license_str значение get_license_str(license_classifier_list, license_line_list)
215   Записывает в package_licenses[dist.key] значение (dist.version, license_str)
217 Записывает в package_licenses значение dict[str,str](sorted(package_licenses.items()))
218 Вызывает print_license_table(package_licenses)
```

<a id="sym-2108217"></a>

## install_debugpy

Plugins/Experimental/PythonScriptPlugin/Content/Python/debugpy_unreal.py, строка 34 · function

```
install_debugpy()
```

AST · строки 34–38

```
35 Операция — '''Attempt to install the debugpy module using pip'''
36 Операция — import subprocess
37 Вызывает subprocess.check_call([_PYTHON_INTERPRETER_PATH, '-m', 'ensurepip'])
38 Вызывает subprocess.check_call([_PYTHON_INTERPRETER_PATH, '-m', 'pip', 'install', '-q', '--no-warn-script-location', 'debugpy'])
```

<a id="sym-2108218"></a>

## start

Plugins/Experimental/PythonScriptPlugin/Content/Python/debugpy_unreal.py, строка 40 · function

```
start(port=5678)
```

AST · строки 40–54

```
41 Операция — '''Start a debugging session on the given port and wait for a debugger to attach'''
42 Защищённый блок — try
43   Операция — import debugpy
44   Обработчик исключения — except ImportError
45     Вызывает print('Failed to import debugpy! Use debugpy_unreal.install_debugpy() to attempt installation.')
49 Вызывает debugpy.configure(python=_PYTHON_INTERPRETER_PATH)
51 Вызывает debugpy.listen(port)
52 Вызывает print('Waiting for a debugger to attach...')
53 Вызывает debugpy.wait_for_client()
54 Вызывает print('Debugger attached! Use debugpy_unreal.breakpoint() to break into the debugger.')
```

<a id="sym-2108219"></a>

## breakpoint

Plugins/Experimental/PythonScriptPlugin/Content/Python/debugpy_unreal.py, строка 56 · function

```
breakpoint()
```

AST · строки 56–59

```
57 Операция — '''Instruct the attached debugger to breakpoint on the next statement executed'''
58 Операция — import debugpy
59 Вызывает debugpy.breakpoint()
```

<a id="sym-2108220"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 39 · function

```
__init__(self)
```

AST · строки 39–43

```
40 Записывает в self.multicast_ttl значение DEFAULT_MULTICAST_TTL
41 Записывает в self.multicast_group_endpoint значение DEFAULT_MULTICAST_GROUP_ENDPOINT
42 Записывает в self.multicast_bind_address значение DEFAULT_MULTICAST_BIND_ADDRESS
43 Записывает в self.command_endpoint значение DEFAULT_COMMAND_ENDPOINT
```

<a id="sym-2108221"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 52 · function

```
__init__(self, config=RemoteExecutionConfig())
```

AST · строки 52–56

```
53 Записывает в self._config значение config
54 Записывает в self._broadcast_connection значение None
55 Записывает в self._command_connection значение None
56 Записывает в self._node_id значение str(_uuid.uuid4())
```

<a id="sym-2108222"></a>

## remote_nodes

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 59 · function

```
remote_nodes(self)
```

AST · строки 59–66

```
60 Операция — '''
    Get the current set of discovered remote "nodes" (Unreal Editor instances running Python).

    Returns:
        list: A list of dicts containg the node ID and the other data.
    '''
66 Возвращает self._broadcast_connection.remote_nodes if self._broadcast_connection else []
```

<a id="sym-2108223"></a>

## start

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 68 · function

```
start(self)
```

AST · строки 68–73

```
69 Операция — '''
    Start the remote execution session. This will begin the discovey process for remote "nodes" (Unreal Editor instances running Python).
    '''
72 Записывает в self._broadcast_connection значение _RemoteExecutionBroadcastConnection(self._config, self._node_id)
73 Вызывает self._broadcast_connection.open()
```

<a id="sym-2108224"></a>

## stop

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 75 · function

```
stop(self)
```

AST · строки 75–82

```
76 Операция — '''
    Stop the remote execution session. This will end the discovey process for remote "nodes" (Unreal Editor instances running Python), and close any open command connection.
    '''
79 Вызывает self.close_command_connection()
80 Если self._broadcast_connection
81   Вызывает self._broadcast_connection.close()
82   Записывает в self._broadcast_connection значение None
```

<a id="sym-2108225"></a>

## has_command_connection

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 84 · function

```
has_command_connection(self)
```

AST · строки 84–91

```
85 Операция — '''
    Check whether the remote execution session has an active command connection.

    Returns:
        bool: True if the remote execution session has an active command connection, False otherwise.
    '''
91 Возвращает self._command_connection is not None
```

<a id="sym-2108226"></a>

## open_command_connection

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 93 · function

```
open_command_connection(self, remote_node_id)
```

AST · строки 93–101

```
94 Операция — '''
    Open a command connection to the given remote "node" (a Unreal Editor instance running Python), closing any command connection that may currently be open.

    Args:
        remote_node_id (string): The ID of the remote node (this can be obtained by querying `remote_nodes`).
    '''
100 Записывает в self._command_connection значение _RemoteExecutionCommandConnection(self._config, self._node_id, remote_node_id)
101 Вызывает self._command_connection.open(self._broadcast_connection)
```

<a id="sym-2108227"></a>

## close_command_connection

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 103 · function

```
close_command_connection(self)
```

AST · строки 103–109

```
104 Операция — '''
    Close any command connection that may currently be open.
    '''
107 Если self._command_connection
108   Вызывает self._command_connection.close(self._broadcast_connection)
109   Записывает в self._command_connection значение None
```

<a id="sym-2108228"></a>

## run_command

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 111 · function

```
run_command(self, command, unattended=True, exec_mode=MODE_EXEC_FILE, raise_on_failure=False)
```

AST · строки 111–127

```
112 Операция — '''
    Run a command remotely based on the current command connection.

    Args:
        command (string): The Python command to run remotely.
        unattended (bool): True to run this command in "unattended" mode (suppressing some UI).
        exec_mode (string): The execution mode to use as a string value (must be one of MODE_EXEC_FILE, MODE_EXEC_STATEMENT, or MODE_EVAL_STATEMENT).
        raise_on_failure (bool): True to raise a RuntimeError if the command fails on the remote target.

    Returns:
        dict: The result from running the remote command (see `command_result` from the protocol definition).
    '''
124 Записывает в data значение self._command_connection.run_command(command, unattended, exec_mode)
125 Если raise_on_failure and not data['success']
126   Выбрасывает исключение — raise RuntimeError('Remote Python Command failed! {0}'.format(data['result']))
127 Возвращает data
```

<a id="sym-2108229"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 137 · function

```
__init__(self, data, now=None)
```

AST · строки 137–139

```
138 Записывает в self.data значение data
139 Записывает в self._last_pong значение _time_now(now)
```

<a id="sym-2108230"></a>

## should_timeout

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 141 · function

```
should_timeout(self, now=None)
```

AST · строки 141–151

```
142 Операция — '''
    Check to see whether this remote node should be considered timed-out.

    Args:
        now (float): The current timestamp.

    Returns:
        bool: True of the node has exceeded the timeout limit (`_NODE_TIMEOUT_SECONDS`), False otherwise.
    '''
151 Возвращает (self._last_pong + _NODE_TIMEOUT_SECONDS) < _time_now(now)
```

<a id="sym-2108231"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 157 · function

```
__init__(self)
```

AST · строки 157–159

```
158 Записывает в self._remote_nodes значение {}
159 Записывает в self._remote_nodes_lock значение _threading.RLock()
```

<a id="sym-2108232"></a>

## remote_nodes

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 162 · function

```
remote_nodes(self)
```

AST · строки 162–175

```
163 Операция — '''
    Get the current set of discovered remote "nodes" (Unreal Editor instances running Python).

    Returns:
        list: A list of dicts containg the node ID and the other data.
    '''
169 В контексте — with self._remote_nodes_lock
170   Записывает в remote_nodes_list значение []
171   Цикл — for node_id, node in self._remote_nodes.items()
172     Записывает в remote_node_data значение dict(node.data)
173     Записывает в remote_node_data['node_id'] значение node_id
174     Вызывает remote_nodes_list.append(remote_node_data)
175   Возвращает remote_nodes_list
```

<a id="sym-2108233"></a>

## update_remote_node

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 177 · function

```
update_remote_node(self, node_id, node_data, now=None)
```

AST · строки 177–190

```
178 Операция — '''
    Update a remote node, replacing any existing data.

    Args:
        node_id (str): The ID of the remote node (from its "pong" reponse).
        node_data (dict): The data representing this node (from its "pong" reponse).
        now (float): The timestamp at which this node was last seen.
    '''
186 Записывает в now значение _time_now(now)
187 В контексте — with self._remote_nodes_lock
188   Если node_id not in self._remote_nodes
189     Вызывает _logger.debug('Found Node {0}: {1}'.format(node_id, node_data))
190   Записывает в self._remote_nodes[node_id] значение _RemoteExecutionNode(node_data, now)
```

<a id="sym-2108234"></a>

## timeout_remote_nodes

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 192 · function

```
timeout_remote_nodes(self, now=None)
```

AST · строки 192–204

```
193 Операция — '''
    Check to see whether any remote nodes should be considered timed-out, and if so, remove them from this set.

    Args:
        now (float): The current timestamp.
    '''
199 Записывает в now значение _time_now(now)
200 В контексте — with self._remote_nodes_lock
201   Цикл — for node_id, node in list(self._remote_nodes.items())
202     Если node.should_timeout(now)
203       Вызывает _logger.debug('Lost Node {0}: {1}'.format(node_id, node.data))
204       Операция — del self._remote_nodes[node_id]
```

<a id="sym-2108235"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 214 · function

```
__init__(self, config, node_id)
```

AST · строки 214–220

```
215 Записывает в self._config значение config
216 Записывает в self._node_id значение node_id
217 Записывает в self._nodes значение None
218 Записывает в self._running значение False
219 Записывает в self._broadcast_socket значение None
220 Записывает в self._broadcast_listen_thread значение None
```

<a id="sym-2108236"></a>

## remote_nodes

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 223 · function

```
remote_nodes(self)
```

AST · строки 223–230

```
224 Операция — '''
    Get the current set of discovered remote "nodes" (Unreal Editor instances running Python).

    Returns:
        list: A list of dicts containg the node ID and the other data.
    '''
230 Возвращает self._nodes.remote_nodes if self._nodes else []
```

<a id="sym-2108237"></a>

## open

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 232 · function

```
open(self)
```

AST · строки 232–240

```
233 Операция — '''
    Open the UDP based messaging and discovery connection. This will begin the discovey process for remote "nodes" (Unreal Editor instances running Python).
    '''
236 Записывает в self._running значение True
237 Записывает в self._last_ping значение None
238 Записывает в self._nodes значение _RemoteExecutionBroadcastNodes()
239 Вызывает self._init_broadcast_socket()
240 Вызывает self._init_broadcast_listen_thread()
```

<a id="sym-2108238"></a>

## close

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 242 · function

```
close(self)
```

AST · строки 242–252

```
243 Операция — '''
    Close the UDP based messaging and discovery connection. This will end the discovey process for remote "nodes" (Unreal Editor instances running Python).
    '''
246 Записывает в self._running значение False
247 Если self._broadcast_listen_thread
248   Вызывает self._broadcast_listen_thread.join()
249 Если self._broadcast_socket
250   Вызывает self._broadcast_socket.close()
251   Записывает в self._broadcast_socket значение None
252 Записывает в self._nodes значение None
```

<a id="sym-2108239"></a>

## _init_broadcast_socket

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 254 · function

```
_init_broadcast_socket(self)
```

AST · строки 254–268

```
255 Операция — '''
    Initialize the UDP based broadcast socket based on the current configuration.
    '''
258 Записывает в self._broadcast_socket значение _socket.socket(_socket.AF_INET, _socket.SOCK_DGRAM, _socket.IPPROTO_UDP)
259 Если hasattr(_socket, 'SO_REUSEPORT')
260   Вызывает self._broadcast_socket.setsockopt(_socket.SOL_SOCKET, _socket.SO_REUSEPORT, 1)
261 Иначе
262   Вызывает self._broadcast_socket.setsockopt(_socket.SOL_SOCKET, _socket.SO_REUSEADDR, 1)
263 Вызывает self._broadcast_socket.bind((self._config.multicast_bind_address, self._config.multicast_group_endpoint[1]))
264 Вызывает self._broadcast_socket.setsockopt(_socket.IPPROTO_IP, _socket.IP_MULTICAST_LOOP, 1)
265 Вызывает self._broadcast_socket.setsockopt(_socket.IPPROTO_IP, _socket.IP_MULTICAST_TTL, self._config.multicast_ttl)
266 Вызывает self._broadcast_socket.setsockopt(_socket.IPPROTO_IP, _socket.IP_MULTICAST_IF, _socket.inet_aton(self._config.multicast_bind_address))
267 Вызывает self._broadcast_socket.setsockopt(_socket.IPPROTO_IP, _socket.IP_ADD_MEMBERSHIP, _socket.inet_aton(self._config.multicast_group_endpoint[0]) + _socket.inet_aton(self._config.multicast_bind_address))
268 Вызывает self._broadcast_socket.settimeout(0.1)
```

<a id="sym-2108240"></a>

## _init_broadcast_listen_thread

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 270 · function

```
_init_broadcast_listen_thread(self)
```

AST · строки 270–276

```
271 Операция — '''
    Initialize the listen thread for the UDP based broadcast socket to allow discovery to run async.
    '''
274 Записывает в self._broadcast_listen_thread значение _threading.Thread(target=self._run_broadcast_listen_thread)
275 Записывает в self._broadcast_listen_thread.daemon значение True
276 Вызывает self._broadcast_listen_thread.start()
```

<a id="sym-2108241"></a>

## _run_broadcast_listen_thread

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 278 · function

```
_run_broadcast_listen_thread(self)
```

AST · строки 278–302

```
279 Операция — '''
    Main loop for the listen thread that handles processing discovery messages.
    '''
282 Цикл с условием — while self._running: # Receive and process all pending data
284   Цикл с условием — while True
285     Защищённый блок — try
286       Записывает в data значение b''
287       Цикл с условием — while True
288         Записывает в part значение self._broadcast_socket.recv(DEFAULT_RECEIVE_BUFFER_SIZE)
289         Обновляет data операцией += с part
290         Если len(part) < DEFAULT_RECEIVE_BUFFER_SIZE
291           Выходит из ближайшего цикла или switch — break
292       Обработчик исключения — except _socket.timeout
293         Записывает в data значение None
294     Если data
295       Вызывает self._handle_data(data)
296     Иначе
297       Выходит из ближайшего цикла или switch — break
299   Записывает в now значение _time_now()
300   Вызывает self._broadcast_ping(now)
301   Вызывает self._nodes.timeout_remote_nodes(now)
302   Вызывает _time.sleep(0.1)
```

<a id="sym-2108242"></a>

## _broadcast_message

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 304 · function

```
_broadcast_message(self, message)
```

AST · строки 304–311

```
305 Операция — '''
    Broadcast the given message over the UDP socket to anything that might be listening.

    Args:
        message (_RemoteExecutionMessage): The message to broadcast.
    '''
311 Вызывает self._broadcast_socket.sendto(message.to_json_bytes(), self._config.multicast_group_endpoint)
```

<a id="sym-2108243"></a>

## _broadcast_ping

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 313 · function

```
_broadcast_ping(self, now=None)
```

AST · строки 313–323

```
314 Операция — '''
    Broadcast a "ping" message over the UDP socket to anything that might be listening.

    Args:
        now (float): The current timestamp.
    '''
320 Записывает в now значение _time_now(now)
321 Если not self._last_ping or ((self._last_ping + _NODE_PING_SECONDS) < now)
322   Записывает в self._last_ping значение now
323   Вызывает self._broadcast_message(_RemoteExecutionMessage(_TYPE_PING, self._node_id))
```

<a id="sym-2108244"></a>

## broadcast_open_connection

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 325 · function

```
broadcast_open_connection(self, remote_node_id)
```

AST · строки 325–335

```
326 Операция — '''
    Broadcast an "open_connection" message over the UDP socket to be handled by the specified remote node.

    Args:
        remote_node_id (string): The ID of the remote node that we want to open a command connection with.
    '''
332 Вызывает self._broadcast_message(_RemoteExecutionMessage(_TYPE_OPEN_CONNECTION, self._node_id, remote_node_id, { 'command_ip': self._config.command_endpoint[0], 'command_port': self._config.command_endpoint[1], }))
```

<a id="sym-2108245"></a>

## broadcast_close_connection

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 337 · function

```
broadcast_close_connection(self, remote_node_id)
```

AST · строки 337–344

```
338 Операция — '''
    Broadcast a "close_connection" message over the UDP socket to be handled by the specified remote node.

    Args:
        remote_node_id (string): The ID of the remote node that we want to close a command connection with.
    '''
344 Вызывает self._broadcast_message(_RemoteExecutionMessage(_TYPE_CLOSE_CONNECTION, self._node_id, remote_node_id))
```

<a id="sym-2108246"></a>

## _handle_data

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 346 · function

```
_handle_data(self, data)
```

AST · строки 346–355

```
347 Операция — '''
    Handle data received from the UDP broadcast socket.

    Args:
        data (bytes): The raw bytes received from the socket.
    '''
353 Записывает в message значение _RemoteExecutionMessage(None, None)
354 Если message.from_json_bytes(data)
355   Вызывает self._handle_message(message)
```

<a id="sym-2108247"></a>

## _handle_message

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 357 · function

```
_handle_message(self, message)
```

AST · строки 357–369

```
358 Операция — '''
    Handle a message received from the UDP broadcast socket.

    Args:
        message (_RemoteExecutionMessage): The message received from the socket.
    '''
364 Если not message.passes_receive_filter(self._node_id)
365   Завершает вызов без значения
366 Если message.type_ == _TYPE_PONG
367   Вызывает self._handle_pong_message(message)
368   Завершает вызов без значения
369 Вызывает _logger.debug('Unhandled remote execution message type "{0}"'.format(message.type_))
```

<a id="sym-2108248"></a>

## _handle_pong_message

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 371 · function

```
_handle_pong_message(self, message)
```

AST · строки 371–378

```
372 Операция — '''
    Handle a "pong" message received from the UDP broadcast socket.

    Args:
        message (_RemoteExecutionMessage): The message received from the socket.
    '''
378 Вызывает self._nodes.update_remote_node(message.source, message.data)
```

<a id="sym-2108249"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 389 · function

```
__init__(self, config, node_id, remote_node_id)
```

AST · строки 389–394

```
390 Записывает в self._config значение config
391 Записывает в self._node_id значение node_id
392 Записывает в self._remote_node_id значение remote_node_id
393 Записывает в self._command_listen_socket значение None
394 Записывает в self._command_channel_socket значение _socket.socket()
```

<a id="sym-2108250"></a>

## open

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 396 · function

```
open(self, broadcast_connection)
```

AST · строки 396–405

```
397 Операция — '''
    Open the TCP based command connection, and wait to accept the connection from the remote party.

    Args:
        broadcast_connection (_RemoteExecutionBroadcastConnection): The broadcast connection to send UDP based messages over.
    '''
403 Записывает в self._nodes значение _RemoteExecutionBroadcastNodes()
404 Вызывает self._init_command_listen_socket()
405 Вызывает self._try_accept(broadcast_connection)
```

<a id="sym-2108251"></a>

## close

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 407 · function

```
close(self, broadcast_connection)
```

AST · строки 407–420

```
408 Операция — '''
    Close the TCP based command connection, attempting to notify the remote party.

    Args:
        broadcast_connection (_RemoteExecutionBroadcastConnection): The broadcast connection to send UDP based messages over.
    '''
414 Вызывает broadcast_connection.broadcast_close_connection(self._remote_node_id)
415 Если self._command_channel_socket
416   Вызывает self._command_channel_socket.close()
417   Записывает в self._command_channel_socket значение None
418 Если self._command_listen_socket
419   Вызывает self._command_listen_socket.close()
420   Записывает в self._command_listen_socket значение None
```

<a id="sym-2108252"></a>

## run_command

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 422 · function

```
run_command(self, command, unattended, exec_mode)
```

AST · строки 422–440

```
423 Операция — '''
    Run a command on the remote party.

    Args:
        command (string): The Python command to run remotely.
        unattended (bool): True to run this command in "unattended" mode (suppressing some UI).
        exec_mode (string): The execution mode to use as a string value (must be one of MODE_EXEC_FILE, MODE_EXEC_STATEMENT, or MODE_EVAL_STATEMENT).

    Returns:
        dict: The result from running the remote command (see `command_result` from the protocol definition).
    '''
434 Вызывает self._send_message(_RemoteExecutionMessage(_TYPE_COMMAND, self._node_id, self._remote_node_id, { 'command': command, 'unattended': unattended, 'exec_mode': exec_mode, }))
439 Записывает в result значение self._receive_message(_TYPE_COMMAND_RESULT)
440 Возвращает result.data
```

<a id="sym-2108253"></a>

## _send_message

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 442 · function

```
_send_message(self, message)
```

AST · строки 442–449

```
443 Операция — '''
    Send the given message over the TCP socket to the remote party.

    Args:
        message (_RemoteExecutionMessage): The message to send.
    '''
449 Вызывает self._command_channel_socket.sendall(message.to_json_bytes())
```

<a id="sym-2108254"></a>

## _receive_message

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 451 · function

```
_receive_message(self, expected_type)
```

AST · строки 451–471

```
452 Операция — '''
    Receive a message over the TCP socket from the remote party.

    Args:
        expected_type (string): The type of message we expect to receive.

    Returns:
        The message that was received.
    '''
461 Записывает в data значение b''
462 Цикл с условием — while True
463   Записывает в part значение self._command_channel_socket.recv(DEFAULT_RECEIVE_BUFFER_SIZE)
464   Обновляет data операцией += с part
465   Если len(part) < DEFAULT_RECEIVE_BUFFER_SIZE
466     Выходит из ближайшего цикла или switch — break
467 Если data
468   Записывает в message значение _RemoteExecutionMessage(None, None)
469   Если message.from_json_bytes(data) and message.passes_receive_filter(self._node_id) and message.type_ == expected_type
470     Возвращает message
471 Выбрасывает исключение — raise RuntimeError('Remote party failed to send a valid response!')
```

<a id="sym-2108255"></a>

## _init_command_listen_socket

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 473 · function

```
_init_command_listen_socket(self)
```

AST · строки 473–484

```
474 Операция — '''
    Initialize the TCP based command socket based on the current configuration, and set it to listen for an incoming connection.
    '''
477 Записывает в self._command_listen_socket значение _socket.socket(_socket.AF_INET, _socket.SOCK_STREAM, _socket.IPPROTO_TCP)
478 Если hasattr(_socket, 'SO_REUSEPORT')
479   Вызывает self._command_listen_socket.setsockopt(_socket.SOL_SOCKET, _socket.SO_REUSEPORT, 1)
480 Иначе
481   Вызывает self._command_listen_socket.setsockopt(_socket.SOL_SOCKET, _socket.SO_REUSEADDR, 1)
482 Вызывает self._command_listen_socket.bind(self._config.command_endpoint)
483 Вызывает self._command_listen_socket.listen(1)
484 Вызывает self._command_listen_socket.settimeout(5)
```

<a id="sym-2108256"></a>

## _try_accept

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 486 · function

```
_try_accept(self, broadcast_connection)
```

AST · строки 486–501

```
487 Операция — '''
    Wait to accept a connection on the TCP based command connection. This makes 6 attempts to receive a connection, waiting for 5 seconds between each attempt (30 seconds total).

    Args:
        broadcast_connection (_RemoteExecutionBroadcastConnection): The broadcast connection to send UDP based messages over.
    '''
493 Цикл — for _n in range(6)
494   Вызывает broadcast_connection.broadcast_open_connection(self._remote_node_id)
495   Защищённый блок — try
496     Записывает в self._command_channel_socket значение self._command_listen_socket.accept()[0]
497     Вызывает self._command_channel_socket.setblocking(True)
498     Завершает вызов без значения
499     Обработчик исключения — except _socket.timeout
500       Переходит к следующей итерации — continue
501 Выбрасывает исключение — raise RuntimeError('Remote party failed to attempt the command socket connection!')
```

<a id="sym-2108257"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 513 · function

```
__init__(self, type_, source, dest=None, data=None)
```

AST · строки 513–517

```
514 Записывает в self.type_ значение type_
515 Записывает в self.source значение source
516 Записывает в self.dest значение dest
517 Записывает в self.data значение data
```

<a id="sym-2108258"></a>

## passes_receive_filter

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 519 · function

```
passes_receive_filter(self, node_id)
```

AST · строки 519–529

```
520 Операция — '''
    Test to see whether this message should be received by the current node (wasn't sent to itself, and has a compatible destination ID). Args: node_id (string): The ID of the local "node" (this session). Returns: bool: True if this message should be received by the current node, False otherwise. '''
529 Возвращает self.source != node_id and (not self.dest or self.dest == node_id)
```

<a id="sym-2108259"></a>

## to_json

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 531 · function

```
to_json(self)
```

AST · строки 531–552

```
532 Операция — '''
    Convert this message to its JSON representation.

    Returns:
        str: The JSON representation of this message.
    '''
538 Если not self.type_
539   Выбрасывает исключение — raise ValueError('"type" cannot be empty!')
540 Если not self.source
541   Выбрасывает исключение — raise ValueError('"source" cannot be empty!')
542 Записывает в json_obj значение { 'version': _PROTOCOL_VERSION, 'magic': _PROTOCOL_MAGIC, 'type': self.type_, 'source': self.source, }
548 Если self.dest
549   Записывает в json_obj['dest'] значение self.dest
550 Если self.data
551   Записывает в json_obj['data'] значение self.data
552 Возвращает _json.dumps(json_obj, ensure_ascii=False)
```

<a id="sym-2108260"></a>

## to_json_bytes

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 554 · function

```
to_json_bytes(self)
```

AST · строки 554–562

```
555 Операция — '''
    Convert this message to its JSON representation as UTF-8 bytes.

    Returns:
        bytes: The JSON representation of this message as UTF-8 bytes.
    '''
561 Записывает в json_str значение self.to_json()
562 Возвращает json_str.encode('utf-8')
```

<a id="sym-2108261"></a>

## from_json

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 564 · function

```
from_json(self, json_str)
```

AST · строки 564–592

```
565 Операция — '''
    Parse this message from its JSON representation.

    Args:
        json_str (str): The JSON representation of this message.

    Returns:
        bool: True if this message could be parsed, False otherwise.
    '''
574 Защищённый блок — try
575   Записывает в json_obj значение _json.loads(json_str)
577   Если json_obj['version'] != _PROTOCOL_VERSION
578     Выбрасывает исключение — raise ValueError('"version" is incorrect (got {0}, expected {1})!'.format(json_obj['version'], _PROTOCOL_VERSION))
579   Если json_obj['magic'] != _PROTOCOL_MAGIC
580     Выбрасывает исключение — raise ValueError('"magic" is incorrect (got "{0}", expected "{1}")!'.format(json_obj['magic'], _PROTOCOL_MAGIC))
582   Записывает в local_type значение json_obj['type']
583   Записывает в local_source значение json_obj['source']
584   Записывает в self.type_ значение local_type
585   Записывает в self.source значение local_source
587   Записывает в self.dest значение json_obj.get('dest')
588   Записывает в self.data значение json_obj.get('data')
589   Обработчик исключения — except Exception as e
590     Вызывает _logger.error('Failed to deserialize JSON "{0}": {1}'.format(json_str, str(e)))
591     Возвращает False
592 Возвращает True
```

<a id="sym-2108262"></a>

## from_json_bytes

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 594 · function

```
from_json_bytes(self, json_bytes)
```

AST · строки 594–605

```
595 Операция — '''
    Parse this message from its JSON representation as UTF-8 bytes.

    Args:
        json_bytes (bytes): The JSON representation of this message as UTF-8 bytes.

    Returns:
        bool: True if this message could be parsed, False otherwise.
    '''
604 Записывает в json_str значение json_bytes.decode('utf-8')
605 Возвращает self.from_json(json_str)
```

<a id="sym-2108263"></a>

## _time_now

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 607 · function

```
_time_now(now=None)
```

AST · строки 607–617

```
608 Операция — '''
    Utility function to resolve a potentially cached time value.

    Args:
        now (float): The cached timestamp, or None to return the current time.

    Returns:
        float: The cached timestamp (if set), otherwise the current time.
    '''
617 Возвращает _time.time() if now is None else now
```

<a id="sym-2108264"></a>

## set_log_level

Plugins/Experimental/PythonScriptPlugin/Content/Python/remote_execution.py, строка 623 · function

```
set_log_level(log_level)
```

AST · строки 623–625

```
624 Вызывает _logger.setLevel(log_level)
625 Вызывает _log_handler.setLevel(log_level)
```

<a id="sym-2108265"></a>

## _sc_test_state

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_source_control.py, строка 9 · function

```
_sc_test_state(file_str)
```

AST · строки 9–34

```
10 Вызывает unreal.log("Getting source control state for:\n  {0}".format(file_str))
11 Записывает в state значение unreal.SourceControl.query_file_state(file_str)
14 Если state.is_valid
15   Вызывает unreal.log("is_unknown: {0}".format(state.is_unknown))
16   Вызывает unreal.log("is_source_controlled: {0}".format(state.is_source_controlled))
17   Вызывает unreal.log("can_check_out: {0}".format(state.can_check_out))
18   Вызывает unreal.log("is_checked_out: {0}".format(state.is_checked_out))
19   Вызывает unreal.log("can_check_in: {0}".format(state.can_check_in))
20   Вызывает unreal.log("is_checked_out_other: {0}".format(state.is_checked_out_other))
21   Вызывает unreal.log("checked_out_other: {0}".format(state.checked_out_other))
22   Вызывает unreal.log("is_current: {0}".format(state.is_current))
23   Вызывает unreal.log("can_add: {0}".format(state.can_add))
24   Вызывает unreal.log("is_added: {0}".format(state.is_added))
25   Вызывает unreal.log("can_delete: {0}".format(state.can_delete))
26   Вызывает unreal.log("is_deleted: {0}".format(state.is_deleted))
27   Вызывает unreal.log("is_ignored: {0}".format(state.is_ignored))
28   Вызывает unreal.log("can_edit: {0}".format(state.can_edit))
29   Вызывает unreal.log("is_conflicted: {0}".format(state.is_conflicted))
30   Вызывает unreal.log("can_revert: {0}".format(state.can_revert))
31   Вызывает unreal.log("is_modified: {0}".format(state.is_modified))
32 Иначе
33   Вызывает unreal.log("- state is invalid!")
34 Возвращает state
```

<a id="sym-2108266"></a>

## _sc_get_file_from_state

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_source_control.py, строка 38 · function

```
_sc_get_file_from_state(file_str)
```

AST · строки 38–48

```
39 Записывает в state значение unreal.SourceControl.query_file_state(file_str)
40 Вызывает unreal.log("File string: {0}".format(file_str))
43 Если state.is_valid
44   Вызывает unreal.log("- converted path: {0}".format(state.filename))
45   Возвращает state.filename
46 Иначе
47   Вызывает unreal.log("- state is invalid!")
48   Возвращает ""
```

<a id="sym-2108267"></a>

## _sc_test_file_strings

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_source_control.py, строка 53 · function

```
_sc_test_file_strings()
```

AST · строки 53–69

```
54 Вызывает unreal.log("\nTesting source control file strings.")
58 Записывает в file1 значение _sc_get_file_from_state(r"Texture2D'/Engine/EditorResources/S_Actor.S_Actor'")
60 Записывает в file2 значение _sc_get_file_from_state(r"/Engine/EditorResources/S_Actor.S_Actor")
62 Записывает в file3 значение _sc_get_file_from_state(r"/Engine/EditorResources/S_Actor")
64 Записывает в file4 значение _sc_get_file_from_state(r"Content/EditorResources/S_Actor.uasset")
66 Записывает в file5 значение _sc_get_file_from_state(file4)
68 Записывает в same_paths значение file1 == file2 == file3 == file4 == file5
69 Вызывает unreal.log("The resolved file paths are all the same: {0}".format(same_paths))
```

<a id="sym-2108268"></a>

## main

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_source_control.py, строка 80 · function

```
main()
```

AST · строки 80–229

```
81 Вызывает unreal.log("Source control tests started!")
83 Если not unreal.SourceControl.is_enabled()
84   Вызывает unreal.log("Source control is not currently enabled, please run this test in an environment where source control is enabled.")
85   Завершает вызов без значения
89 Записывает в arg_num значение len(sys.argv)
91 Если arg_num == 1
92   Вызывает unreal.log(("Supply arguments for custom files to test:\n" "  arg1 - source controlled file that is not yet checked out\n" "  arg2 - source controlled file that is checked out and modified\n" "  arg3 - source controlled file that is checked out by another user"))
98 Записывает в file_in_sc значение r"Source\Developer\SourceControl\Private\SourceControlSettings.cpp"
99 Если arg_num > 1
100   Записывает в file_in_sc значение sys.argv[1]
103 Записывает в file_modified значение ""
104 Если arg_num > 2
105   Записывает в file_modified значение sys.argv[2]
108 Записывает в file_other значение ""
109 Если arg_num > 3
110   Записывает в file_other значение sys.argv[3]
114 Вызывает unreal.log("\nDisplaying source control script commands")
115 Вызывает help(unreal.SourceControl)
117 Вызывает unreal.log("\nDisplaying source control file state members")
118 Вызывает help(unreal.SourceControlState)
124 Вызывает _sc_test_file_strings()
127 Вызывает unreal.log("\nTesting state of file not in source control: \\NoSuchFile.txt")
128 Записывает в state значение _sc_test_state(r"\NoSuchFile.txt")
129 Если state.is_source_controlled
130   Вызывает unreal.log_error("Expected '\\NoSuchFile.txt' to not be source controlled.")
133 Если len(file_in_sc)
135   Вызывает unreal.log("\nTesting state of file during check out and revert: {0}".format(file_in_sc))
138   Записывает в state значение _sc_test_state(file_in_sc)
139   Если not state.can_check_out
140     Вызывает unreal.log_error("Expected '{0}' to be able checked out.".format(file_in_sc))
143   Вызывает unreal.SourceControl.check_out_or_add_file(file_in_sc)
144   Записывает в state значение _sc_test_state(file_in_sc)
145   Если not state.is_checked_out
146     Вызывает unreal.log_error("Expected '{0}' to be checked out.".format(file_in_sc))
149   Вызывает unreal.SourceControl.revert_file(file_in_sc)
150   Записывает в state значение _sc_test_state(file_in_sc)
151   Если state.is_checked_out
152     Вызывает unreal.log_error("Expected '{0}' to not be checked out.".format(file_in_sc))
155   Вызывает unreal.log("\nTesting file mark for delete and revert: {0}".format(file_in_sc))
158   Если not state.can_delete
159     Вызывает unreal.log_error("Expected '{0}' to be able to delete.".format(file_in_sc))
162   Вызывает unreal.SourceControl.mark_file_for_delete(file_in_sc)
163   Записывает в state значение _sc_test_state(file_in_sc)
164   Если not state.is_deleted
165     Вызывает unreal.log_error("Expected '{0}' to be marked for delete.".format(file_in_sc))
168   Вызывает unreal.SourceControl.revert_file(file_in_sc)
169   Записывает в state значение _sc_test_state(file_in_sc)
170   Если state.is_deleted
171     Вызывает unreal.log_error("Expected '{0}' to not be marked for delete.".format(file_in_sc))
178   Записывает в file_add значение os.path.join(os.path.dirname(state.filename), "AddTest.txt")
179   Вызывает unreal.log("\nTesting file mark for add and revert: {0}".format(file_add))
180   Вызывает open(file_add, "w+")
183   Записывает в state значение _sc_test_state(file_add)
184   Если not state.can_add
185     Вызывает unreal.log_error("Expected '{0}' to be able to add.".format(file_add))
188   Вызывает unreal.SourceControl.mark_file_for_add(file_add)
189   Записывает в state значение _sc_test_state(file_add)
190   Если not state.is_added
191     Вызывает unreal.log_error("Expected '{0}' to be added.".format(file_add))
192   Если not state.is_source_controlled
193     Вызывает unreal.log_error("Expected '{0}' to be under source control.".format(file_add))
197   Записывает в source_control_preferences значение unreal.get_default_object(unreal.find_object(None, "/Script/SourceControl.SourceControlPreferences"))
198   Записывает в should_delete_files_on_revert_orig_value значение source_control_preferences.get_editor_property("bShouldDeleteNewFilesOnRevert")
199   Вызывает source_control_preferences.set_editor_property("bShouldDeleteNewFilesOnRevert", False)
202   Вызывает unreal.SourceControl.revert_file(file_add)
203   Записывает в state значение _sc_test_state(file_add)
204   Если state.is_source_controlled
205     Вызывает unreal.log_error("Expected '{0}' to not be under source control.".format(file_add))
208   Вызывает os.remove(file_add)
211   Вызывает source_control_preferences.set_editor_property("bShouldDeleteNewFilesOnRevert", should_delete_files_on_revert_orig_value)
215 Если len(file_modified)
216   Вызывает unreal.log("\nTesting file modified state: {0}".format(file_in_sc))
217   Записывает в state значение _sc_test_state(file_modified)
218   Если not state.is_modified
219     Вызывает unreal.log_error("Expected {0} to be modified compared to checked in version and it is not.".format(file_modified))
223 Если len(file_other)
224   Вызывает unreal.log("\nTesting file checked out by another user: {0}".format(file_in_sc))
225   Записывает в state значение _sc_test_state(file_other)
226   Если not state.is_checked_out_other
227     Вызывает unreal.log_error("Expected {0} to be checked out by another user and it is not.".format(file_other))
229 Вызывает unreal.log("Source control tests completed!")
```

<a id="sym-2108269"></a>

## local_print

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 21 · function

```
None local_print(arg: typing.Any)
```

AST · строки 21–23

```
22 Операция — """ Useful for debugging, but mostly to remove warnings about unused variables."""
23 Вызывает print(arg)
```

<a id="sym-2108270"></a>

## take_sequence_types

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 26 · function

```
None take_sequence_types(seq_obj: typing.MutableSequence[typing.Any])
```

AST · строки 26–28

```
27 Операция — """ Test if unreal.Array and unreal.FixedArray can be passed to API expecting a typing.Sequence type. """
28 Вызывает local_print(seq_obj)
```

<a id="sym-2108271"></a>

## take_iterable_types

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 31 · function

```
None take_iterable_types(iter_obj: typing.Iterable[typing.Any])
```

AST · строки 31–33

```
32 Операция — """ Test if containers can be passed to API expecting an iterable type. """
33 Вызывает local_print(iter_obj)
```

<a id="sym-2108272"></a>

## take_set_types

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 36 · function

```
None take_set_types(set_obj: typing.MutableSet[typing.Any])
```

AST · строки 36–38

```
37 Операция — """ Test if unreal.Set can be passed to API expecting a typing.Set type. """
38 Вызывает local_print(set_obj)
```

<a id="sym-2108273"></a>

## take_mapping_types

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 41 · function

```
None take_mapping_types(mapping_obj: typing.MutableMapping[typing.Any, typing.Any])
```

AST · строки 41–43

```
42 Операция — """ Test if unreal.Map can be passed to API expecting a typing.Mapping type. """
43 Вызывает local_print(mapping_obj)
```

<a id="sym-2108274"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 48 · function

```
None __init__(self)
```

AST · строки 48–49

```
49 Записывает в self.callback_count значение 0
```

<a id="sym-2108275"></a>

## delegate_callback

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 51 · function

```
int delegate_callback(self, int_param: int)
```

AST · строки 51–54

```
52 Обновляет self.callback_count операцией += с 1
53 Вызывает local_print(int_param)
54 Возвращает self.callback_count
```

<a id="sym-2108276"></a>

## multicast_delegate_callback

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 56 · function

```
None multicast_delegate_callback(self, str_param: str)
```

AST · строки 56–58

```
57 Обновляет self.callback_count операцией += с 1
58 Вызывает local_print(str_param)
```

<a id="sym-2108277"></a>

## test_name_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 61 · function

```
None test_name_wrapper()
```

AST · строки 61–80

```
62 Обновляет from_default операцией : unreal.Name = с unreal.Name()
63 Вызывает local_print(from_default)
65 Обновляет from_another операцией : unreal.Name = с unreal.Name.cast(from_default)
66 Вызывает local_print(from_another)
68 Обновляет from_copy операцией : unreal.Name = с unreal.Name(from_default)
69 Вызывает local_print(from_copy)
71 Обновляет from_prop операцией : object = с unreal.PyTestStruct().get_editor_property("name")
72 Вызывает local_print(unreal.Name.cast(from_prop))
74 Обновляет from_str операцией : unreal.Name = с unreal.Name("Hi")
75 Обновляет valid операцией : bool = с from_str.is_valid()
76 Вызывает local_print(valid)
78 Обновляет from_str_cast операцией : unreal.Name = с unreal.Name.cast("None")
79 Обновляет none_value операцией : bool = с from_str_cast.is_none()
80 Вызывает local_print(none_value)
```

<a id="sym-2108278"></a>

## test_text_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 83 · function

```
None test_text_wrapper()
```

AST · строки 83–146

```
84 Обновляет from_default операцией : unreal.Text = с unreal.Text()
85 Вызывает local_print(from_default)
87 Обновляет from_another операцией : unreal.Text = с unreal.Text.cast(from_default)
88 Вызывает local_print(from_another)
90 Обновляет from_copy операцией : unreal.Text = с unreal.Text(from_default)
91 Вызывает local_print(from_copy)
93 Обновляет from_prop операцией : object = с unreal.PyTestStruct().get_editor_property("text")
94 Вызывает local_print(unreal.Text.cast(from_prop))
96 Обновляет from_str операцией : unreal.Text = с unreal.Text("Hi")
97 Вызывает local_print(from_str)
99 Обновляет from_str_cast операцией : unreal.Text = с unreal.Text.cast("Some Text")
100 Вызывает local_print(from_str_cast)
102 Обновляет from_float операцией : unreal.Text = с unreal.Text.as_number(10.3)
103 Вызывает local_print(from_float)
105 Обновляет from_int операцией : unreal.Text = с unreal.Text.as_number(100)
106 Вызывает local_print(from_int)
108 Обновляет from_float_pct операцией : unreal.Text = с unreal.Text.as_percent(0.10)
109 Вызывает local_print(from_float_pct)
111 Обновляет from_int_pct операцией : unreal.Text = с unreal.Text.as_percent(1)
112 Вызывает local_print(from_int_pct)
114 Обновляет from_currency операцией : unreal.Text = с unreal.Text.as_currency(650, "US")
115 Вызывает local_print(from_currency)
117 Обновляет empty операцией : bool = с from_str.is_empty() or from_str.is_empty_or_whitespace()
118 Вызывает local_print(empty)
120 Обновляет transient операцией : bool = с from_str.is_transient()
121 Вызывает local_print(transient)
123 Обновляет culture_invariant операцией : bool = с from_str.is_culture_invariant()
124 Вызывает local_print(culture_invariant)
126 Обновляет from_string_table операцией : bool = с from_str.is_from_string_table()
127 Вызывает local_print(from_string_table)
129 Обновляет lower_str операцией : unreal.Text = с from_str.to_lower()
130 Вызывает local_print(lower_str)
132 Обновляет upper_str операцией : unreal.Text = с from_str.to_upper()
133 Вызывает local_print(upper_str)
135 Обновляет fmt_seq_args операцией : unreal.Text = с unreal.Text("Hello {0}! I'm {1} and I'm {2} years old")
136 Обновляет formatted_seq_args операцией : unreal.Text = с fmt_seq_args.format("Everybody", "Joe", 44)
137 Вызывает local_print(formatted_seq_args)
139 Обновляет fmt_mapping_args операцией : unreal.Text = с unreal.Text("Hello {a1}! I'm {a2} and I'm {a3} years old")
140 Обновляет formatted_mapping_args операцией : unreal.Text = с fmt_mapping_args.format({"a1": "Everybody", "a2": "Joe", "a3": 44})
141 Вызывает local_print(formatted_mapping_args)
144 Обновляет fmt_named_args операцией : unreal.Text = с unreal.Text("Hello {a1}! I'm {a2} and I'm {a3} years old")
145 Обновляет formatted_named_args операцией : unreal.Text = с fmt_named_args.format(a1="Everybody", a2="Joe", a3=44)
146 Вызывает local_print(formatted_named_args)
```

<a id="sym-2108279"></a>

## test_delegate_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 149 · function

```
None test_delegate_wrapper()
```

AST · строки 149–178

```
151 Вложенное определение — def callback(int_param: int) -> int:
154 Обновляет from_default операцией : unreal.PyTestDelegate = с unreal.PyTestDelegate()
155 Вызывает local_print(from_default)
157 Обновляет from_another операцией : unreal.PyTestDelegate = с unreal.PyTestDelegate.cast(from_default)
158 Вызывает local_print(from_another)
160 Обновляет from_copy операцией : unreal.PyTestDelegate = с from_default.copy()
161 Вызывает local_print(from_copy)
163 Обновляет from_prop операцией : object = с unreal.PyTestObject().get_editor_property("delegate")
164 Вызывает local_print(unreal.PyTestDelegate.cast(from_prop))
167 Записывает в o значение unreal.PyTestObject()
168 Вызывает from_default.bind_function(o, "delegate_property_callback")
169 Вызывает from_default.bind_callable(callback)
170 Вызывает from_copy.bind_delegate(from_default)
171 Если from_default.is_bound()
172   Обновляет value операцией : int = с from_default.execute(33)
173   Вызывает local_print(value)
174   Вызывает from_default.unbind()
175 Если from_copy.is_bound()
176   Обновляет value операцией : int = с from_copy.execute_if_bound(44)
177   Вызывает local_print(value)
178   Вызывает from_copy.unbind()
```

<a id="sym-2108280"></a>

## test_delegate_wrapper::callback

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 151 · function

```
int test_delegate_wrapper::callback(int_param: int)
```

AST · строки 151–152

```
152 Возвращает int_param * 2
```

<a id="sym-2108281"></a>

## test_multicast_delegate_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 181 · function

```
None test_multicast_delegate_wrapper()
```

AST · строки 181–215

```
183 Вложенное определение — def callback(str_param: str) -> None:
186 Обновляет from_default операцией : unreal.PyTestMulticastDelegate = с unreal.PyTestMulticastDelegate()
187 Вызывает local_print(from_default)
189 Обновляет from_another операцией : unreal.PyTestMulticastDelegate = с unreal.PyTestMulticastDelegate.cast(from_default)
190 Вызывает local_print(from_another)
192 Обновляет from_copy операцией : unreal.PyTestMulticastDelegate = с from_default.copy()
193 Вызывает local_print(from_copy)
195 Обновляет from_prop операцией : object = с unreal.PyTestObject().get_editor_property("multicast_delegate")
196 Вызывает local_print(unreal.PyTestMulticastDelegate.cast(from_prop))
198 Обновляет bound операцией : bool = с from_default.is_bound()
199 Вызывает local_print(bound)
201 Записывает в o значение unreal.PyTestObject()
202 Вызывает from_default.add_function(o, "multicast_delegate_property_callback")
203 Вызывает from_default.remove_function(o, "multicast_delegate_property_callback")
204 Вызывает from_default.add_function_unique(o, "multicast_delegate_property_callback")
205 Обновляет func_in операцией : bool = с from_default.contains_function(o, "multicast_delegate_property_callback")
206 Вызывает from_default.remove_object(o)
207 Вызывает from_default.add_callable(callback)
208 Вызывает from_default.remove_callable(callback)
209 Вызывает from_default.add_callable_unique(callback)
210 Обновляет callable_in операцией : bool = с from_default.contains_callable(callable)
211 Вызывает from_default.remove_callable(callback)
212 Вызывает from_default.clear()
213 Обновляет bound операцией : bool = с from_default.is_bound()
214 Если func_in or callable_in or bound
215   Вызывает from_default.broadcast("hi")
```

<a id="sym-2108282"></a>

## test_multicast_delegate_wrapper::callback

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 183 · function

```
None test_multicast_delegate_wrapper::callback(str_param: str)
```

AST · строки 183–184

```
184 Вызывает local_print(str_param)
```

<a id="sym-2108283"></a>

## test_field_type_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 218 · function

```
None test_field_type_wrapper()
```

AST · строки 218–238

```
219 Обновляет from_default операцией : unreal.FieldPath = с unreal.FieldPath()
220 Вызывает local_print(from_default)
222 Обновляет from_another операцией : unreal.FieldPath = с unreal.FieldPath(from_default)
223 Вызывает local_print(from_another)
225 Обновляет from_copy операцией : unreal.FieldPath = с from_default.copy()
226 Вызывает local_print(from_copy)
228 Обновляет from_prop операцией : object = с unreal.PyTestObject().get_editor_property("field_path")
229 Вызывает local_print(unreal.FieldPath.cast(from_prop))
231 Обновляет from_str операцией : unreal.FieldPath = с unreal.FieldPath("some_path")
232 Вызывает local_print(from_str)
234 Обновляет from_str_cast операцией : unreal.FieldPath = с unreal.FieldPath.cast("some_path")
235 Вызывает local_print(from_str_cast)
237 Обновляет valid операцией : bool = с from_str.is_valid()
238 Вызывает local_print(valid)
```

<a id="sym-2108284"></a>

## test_enum_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 241 · function

```
None test_enum_wrapper()
```

AST · строки 241–255

```
242 Обновляет from_value операцией : unreal.PyTestEnum = с unreal.PyTestEnum.ONE
243 Вызывает local_print(from_value)
245 Обновляет from_another операцией : unreal.PyTestEnum = с unreal.PyTestEnum.cast(from_value)
246 Вызывает local_print(from_another)
248 Обновляет from_prop операцией : object = с unreal.PyTestObject().get_editor_property("enum")
249 Вызывает local_print(unreal.PyTestEnum.cast(from_prop))
251 Обновляет static_enum операцией : unreal.Enum = с unreal.PyTestEnum.static_enum()
252 Вызывает local_print(static_enum)
254 Обновляет name операцией : unreal.Text = с from_value.get_display_name()
255 Вызывает local_print(name)
```

<a id="sym-2108285"></a>

## test_struct_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 258 · function

```
None test_struct_wrapper()
```

AST · строки 258–308

```
259 Операция — """ Ensures that the struct wrapper is correctly hinted. """
260 Обновляет from_default операцией : unreal.PyTestStruct = с unreal.PyTestStruct()
261 Вызывает local_print(from_default)
263 Обновляет from_another операцией : unreal.PyTestStruct = с unreal.PyTestStruct.cast(from_default)
264 Вызывает local_print(from_another)
266 Обновляет from_prop операцией : object = с unreal.PyTestObject().get_editor_property("struct")
267 Вызывает local_print(unreal.PyTestStruct.cast(from_prop))
269 Обновляет from_dict операцией : unreal.PyTestStruct = с unreal.PyTestStruct.cast({"int": 20, "string": "joe"})
270 Вызывает local_print(from_dict)
272 Обновляет from_seq операцией : unreal.PyTestStruct = с unreal.PyTestStruct.cast([True, 20, 6.4, unreal.PyTestEnum.TWO, "joe"])
273 Вызывает local_print(from_seq)
275 Обновляет from_tuple операцией : unreal.PyTestStruct = с unreal.PyTestStruct.cast(from_default.to_tuple())
276 Вызывает local_print(from_tuple)
278 Обновляет from_upcast операцией : unreal.PyTestStruct = с unreal.PyTestStruct.cast(unreal.PyTestChildStruct())
279 Вызывает local_print(from_upcast)
281 Обновляет from_downcast операцией : unreal.PyTestChildStruct = с unreal.PyTestChildStruct.cast(from_upcast)
282 Вызывает local_print(from_downcast)
284 Обновляет script_struct операцией : unreal.ScriptStruct = с unreal.PyTestStruct.static_struct()
285 Вызывает print(script_struct)
288 Обновляет s операцией : unreal.PyTestStruct = с unreal.PyTestStruct()
289 Записывает в assign_from_dict значение s.assign({"string": "foo"})
290 Вызывает local_print(assign_from_dict)
291 Записывает в assign_from_seq значение s.assign([True, 20, 6.4, unreal.PyTestEnum.TWO, "joe"])
292 Вызывает local_print(assign_from_seq)
293 Записывает в assign_from_other значение s.assign(from_seq)
294 Вызывает local_print(assign_from_other)
295 Записывает в assign_from_derived значение s.assign(unreal.PyTestChildStruct())
296 Вызывает local_print(assign_from_derived)
298 Обновляет values операцией : typing.Tuple[object, ...] = с s.to_tuple()
299 Вызывает local_print(values)
301 Обновляет prop операцией : object = с s.get_editor_property(name="string_array")
302 Обновляет arr_prop операцией : unreal.Array[str] = с unreal.Array.cast(str, prop)
303 Вызывает print(arr_prop)
304 Вызывает s.set_editor_property(name="text", value=unreal.Text("some text"), notify_mode=unreal.PropertyAccessChangeNotifyMode.DEFAULT)
305 Вызывает s.set_editor_properties({"int": 20, "string": "joe"})
307 Обновляет exported_text операцией : str = с s.export_text()
308 Вызывает s.import_text(content=exported_text)
```

<a id="sym-2108286"></a>

## test_object_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 311 · function

```
None test_object_wrapper()
```

AST · строки 311–385

```
312 Операция — """ Ensures that the object wrapper class is correctly hinted. """
313 Обновляет from_default операцией : unreal.PyTestObject = с unreal.PyTestObject()
314 Вызывает local_print(from_default)
316 Обновляет from_another операцией : unreal.PyTestObject = с unreal.PyTestObject.cast(from_default)
317 Вызывает local_print(from_another)
319 Обновляет from_prop операцией : object = с unreal.PyTestTypeHint().get_editor_property("object_prop")
320 Вызывает local_print(unreal.PyTestObject.cast(from_prop))
322 Обновляет from_new операцией : unreal.PyTestObject = с unreal.PyTestObject.cast(unreal.new_object(unreal.PyTestObject.static_class()))
323 Вызывает local_print(from_new)
325 Обновляет from_upcast операцией : unreal.PyTestObject = с unreal.PyTestObject.cast(unreal.new_object(unreal.PyTestChildObject.static_class()))
326 Вызывает local_print(from_upcast)
328 Обновляет from_downcast операцией : unreal.PyTestChildObject = с unreal.PyTestChildObject.cast(from_upcast)
329 Вызывает local_print(from_downcast)
331 Обновляет from_cdo операцией : unreal.PyTestObject = с unreal.PyTestObject.get_default_object()
332 Вызывает local_print(from_cdo)
335 Обновляет static_cls операцией : unreal.Class = с unreal.PyTestObject.static_class()
336 Вызывает local_print(static_cls)
337 Обновляет instance_cls операцией : unreal.Class = с from_default.get_class()
338 Вызывает local_print(instance_cls)
341 Обновляет outer операцией : unreal.Object = с from_default.get_outer()
342 Вызывает local_print(outer)
343 Обновляет typed_outer1 операцией : unreal.Object = с from_default.get_typed_outer(unreal.Object)
344 Обновляет typed_outer2 операцией : unreal.Object = с from_default.get_typed_outer(unreal.Object.static_class())
345 Вызывает local_print(typed_outer1)
346 Вызывает local_print(typed_outer2)
347 Обновляет outermost операцией : unreal.Package = с from_default.get_outermost()
348 Вызывает local_print(outermost)
350 Обновляет external_pkg операцией : bool = с from_default.is_package_external()
351 Вызывает local_print(external_pkg)
353 Обновляет pkg операцией : unreal.Package = с from_default.get_package()
354 Вызывает local_print(pkg)
356 Обновляет name операцией : str = с from_default.get_name()
357 Вызывает local_print(name)
359 Обновляет fname операцией : unreal.Name = с from_default.get_fname()
360 Вызывает local_print(fname)
362 Обновляет fullname операцией : str = с from_default.get_full_name()
363 Вызывает local_print(fullname)
365 Обновляет pathname операцией : str = с from_default.get_path_name()
366 Вызывает local_print(pathname)
368 Обновляет world операцией : typing.Optional[unreal.World] = с from_default.get_world()
369 Вызывает local_print(world)
371 Обновляет modified операцией : bool = с from_default.modify(True)
372 Вызывает local_print(modified)
374 Обновляет renamed операцией : bool = с unreal.PyTestObject().rename(name="NewName" + str(random.randint(0, 1000000)), outer=None)
375 Вызывает local_print(renamed)
377 Вызывает from_default.set_editor_property(name="String", value="foo", notify_mode=unreal.PropertyAccessChangeNotifyMode.DEFAULT)
378 Вызывает from_default.set_editor_properties({"String": "foo", "Int": 14})
379 Обновляет prop операцией : object = с from_default.get_editor_property(name="String")
380 Вызывает local_print(prop)
382 Обновляет retval операцией : int = с from_default.call_method("CallFuncBlueprintNative", (1,))
383 Вызывает local_print(retval)
384 Обновляет retval операцией : int = с from_default.call_method("CallFuncBlueprintNative", kwargs={"value": 1})
385 Вызывает local_print(retval)
```

<a id="sym-2108287"></a>

## test_fixed_array_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 388 · function

```
None test_fixed_array_wrapper()
```

AST · строки 388–417

```
389 Обновляет a операцией : unreal.FixedArray[float] = с unreal.FixedArray(type=float, len=10)
390 Вызывает local_print(a)
392 Обновляет from_another операцией : unreal.FixedArray[float] = с unreal.FixedArray.cast(float, a)
393 Вызывает local_print(from_another)
395 Обновляет from_copy операцией : unreal.FixedArray[float] = с a.copy()
396 Вызывает local_print(from_copy)
398 Обновляет from_list операцией : unreal.FixedArray[int] = с unreal.FixedArray.cast(type=int, obj=[1, 2, 3])
399 Вызывает local_print(from_list)
401 Обновляет from_iterable операцией : unreal.FixedArray[int] = с unreal.FixedArray.cast(int, {0: "0", 1: "1"}.keys())
402 Вызывает local_print(from_iterable)
405 Вызывает take_sequence_types(a)
406 Вызывает take_iterable_types(a)
409 Записывает в a[0] значение 10.0
412 Обновляет flt операцией : float = с a[0]
413 Вызывает local_print(flt)
416 Обновляет poly операцией : unreal.FixedArray[unreal.Object] = с unreal.FixedArray(unreal.Object, 2)
417 Записывает в poly[0] значение unreal.Actor()
```

<a id="sym-2108288"></a>

## test_array_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 420 · function

```
None test_array_wrapper()
```

AST · строки 420–492

```
421 Обновляет a операцией : unreal.Array[str] = с unreal.Array(type=str)
423 Обновляет from_another операцией : unreal.Array[str] = с unreal.Array.cast(type=str, obj=a)
424 Вызывает local_print(from_another)
426 Обновляет from_copy операцией : unreal.Array[str] = с a.copy()
427 Вызывает local_print(from_copy)
429 Обновляет from_prop операцией : object = с unreal.PyTestObject().get_editor_property("string_array")
430 Вызывает local_print(unreal.Array.cast(str, from_prop))
432 Обновляет from_list операцией : unreal.Array[int] = с unreal.Array.cast(int, [1.1, 2.2, 3.3])
433 Вызывает local_print(from_list)
435 Обновляет from_tuple операцией : unreal.Array[int] = с unreal.Array.cast(int, (1, 2, 3))
436 Вызывает local_print(from_tuple)
438 Обновляет from_iterable операцией : unreal.Array[int] = с unreal.Array.cast(int, {0: "0", 1: "1"}.keys())
439 Вызывает local_print(from_iterable)
442 Вызывает take_sequence_types(a)
443 Вызывает take_iterable_types(a)
446 Вызывает a.append("Hello")
449 Вызывает local_print(a.count("b") == 1)
452 Вызывает a.extend(["a", "b"])
453 Вызывает a.extend({"0": 10, "1": 20, "3": 30}.keys())
456 Обновляет index операцией : int = с a.index(value="b", start=0, stop=-1)
457 Вызывает local_print(index)
460 Вызывает a.insert(index=0, value="foo")
463 Обновляет pop_value операцией : str = с a.pop(0)
464 Вызывает local_print(pop_value)
467 Вызывает a.remove("b")
470 Вызывает a.reverse()
473 Вызывает a.sort(key=lambda item: len(item), reverse=True)
474 Вызывает a.sort(key=None, reverse=True)
477 Вызывает a.resize(22)
480 Записывает в a[0] значение "Bingo"
481 Обновляет value операцией : str = с a[0]
482 Вызывает local_print(value)
484 Обновляет name_array операцией : unreal.Array[typing.Union[str, unreal.Name]] = с unreal.Array(unreal.Name)
485 Вызывает name_array.append("hello")
487 Обновляет text_array операцией : unreal.Array[typing.Union[str, unreal.Text]] = с unreal.Array(unreal.Text)
488 Вызывает text_array.append("hello")
490 Обновляет object_array операцией : unreal.Array[typing.Optional[unreal.Object]] = с unreal.Array(unreal.Object)
491 Вызывает object_array.append(None)
492 Вызывает object_array.append(unreal.PyTestObject())
```

<a id="sym-2108289"></a>

## test_set_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 495 · function

```
None test_set_wrapper()
```

AST · строки 495–559

```
496 Обновляет s операцией : unreal.Set[int] = с unreal.Set(type=int)
498 Записывает в from_another значение unreal.Set.cast(type=int, obj=s)
499 Вызывает local_print(from_another)
501 Записывает в from_copy значение s.copy()
502 Вызывает local_print(from_copy)
504 Обновляет from_prop операцией : object = с unreal.PyTestObject().get_editor_property("string_set")
505 Вызывает local_print(unreal.Set.cast(str, from_prop))
507 Обновляет from_set операцией : unreal.Set[int] = с unreal.Set.cast(int, {1, 2, 3})
508 Вызывает local_print(from_set)
510 Обновляет from_list операцией : unreal.Set[int] = с unreal.Set.cast(int, [1.1, 2.2, 3.3])
511 Вызывает local_print(from_list)
513 Обновляет from_tuple операцией : unreal.Set[int] = с unreal.Set.cast(int, (1, 2, 3))
514 Вызывает local_print(from_tuple)
516 Обновляет from_iterable операцией : unreal.Set[int] = с unreal.Set.cast(int, {0: "0", 1: "1"}.keys())
517 Вызывает local_print(from_iterable)
520 Вызывает take_set_types(s)
521 Вызывает take_iterable_types(s)
523 Вызывает s.add(0)
524 Вызывает s.add(1)
525 Вызывает s.discard(0)
526 Вызывает s.add(0)
527 Вызывает s.remove(0)
528 Обновляет poped_out операцией : int = с s.pop()
529 Вызывает local_print(poped_out)
530 Вызывает s.clear()
532 Вызывает s.difference_update({2, 3}, [3, 4])
533 Обновляет diff операцией : unreal.Set[int] = с s.difference({2, 3}, [3, 4])
534 Вызывает local_print(diff)
536 Вызывает s.intersection_update([2, 3, 4, 8, 9])
537 Обновляет intersection операцией : unreal.Set[int] = с s.intersection({1, 2}, [5, 6])
538 Вызывает local_print(intersection)
540 Вызывает s.symmetric_difference_update(from_iterable)
541 Обновляет symmetric_diff операцией : unreal.Set[int] = с s.symmetric_difference(from_iterable)
542 Вызывает local_print(symmetric_diff)
544 Вызывает s.update({2, 3}, [3, 4], (6, 12, 13))
545 Обновляет union операцией : unreal.Set[int] = с s.union({2, 3}, [3, 4], (6, 12, 13))
546 Вызывает local_print(union)
548 Обновляет disjoint операцией : bool = с s.isdisjoint(from_iterable)
549 Вызывает local_print(disjoint)
551 Обновляет subset операцией : bool = с s.issubset(from_iterable)
552 Вызывает local_print(subset)
554 Обновляет superset операцией : bool = с s.issubset(from_iterable)
555 Вызывает local_print(superset)
558 Обновляет poly операцией : unreal.Set[unreal.Object] = с unreal.Set(unreal.Object)
559 Вызывает poly.add(unreal.Actor())
```

<a id="sym-2108290"></a>

## test_map_wrapper

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 562 · function

```
None test_map_wrapper()
```

AST · строки 562–654

```
563 Вызывает local_print("== test_map_hinting ==")
566 Обновляет m операцией : unreal.Map[int, str] = с unreal.Map(key=int, value=str)
569 Вызывает take_mapping_types(m)
572 Записывает в m[0] значение "a"
573 Записывает в m[1] значение "b"
576 Обновляет value операцией : str = с m.__getitem__(1)
577 Вызывает local_print(value)
580 Обновляет m2 операцией : unreal.Map[int, str] = с unreal.Map.cast(key=int, value=str, obj={0: "A", 1: "B"})
581 Вызывает local_print(m2)
582 Обновляет prop операцией : object = с unreal.PyTestObject().get_editor_property("string_int_map")
583 Вызывает local_print(unreal.Map.cast(str, int, prop))
586 Обновляет m3 операцией : unreal.Map[int, str] = с m2.copy()
587 Вызывает local_print(m3)
590 Обновляет m4 операцией : unreal.Map[str, float] = с unreal.Map.fromkeys(sequence=["A", "B", "C"], value=0.0)
591 Обновляет m5 операцией : unreal.Map[str, float] = с unreal.Map.fromkeys(("A", "B", "C"), 0.0)
592 Обновляет m6 операцией : unreal.Map[str, float] = с unreal.Map.fromkeys({"A": 0, "B": 1, "C": 2}, 0.0)
593 Вызывает local_print(m4)
594 Вызывает local_print(m5)
595 Вызывает local_print(m6)
598 Обновляет value операцией : str = с m.get(0)
599 Вызывает local_print(value)
600 Обновляет value операцией : str = с m.get(key=0, default="bar")
601 Вызывает local_print(value)
604 Обновляет value операцией : str = с m.setdefault(99)
605 Вызывает local_print(value)
606 Обновляет value операцией : str = с m.setdefault(key=44, default="foo")
607 Вызывает local_print(value)
610 Обновляет value операцией : str = с m.pop(99)
611 Вызывает local_print(value)
612 Обновляет value операцией : str = с m.pop(99, "joe")
613 Вызывает local_print(value)
614 Обновляет value операцией : str = с m.pop(key=99, default="joe")
615 Вызывает local_print(value)
618 Обновляет item операцией : tuple[int, str] = с m.popitem()
619 Вызывает local_print(item)
622 Вызывает m.update([(10, "A"), (20, "B")])
623 Вызывает m.update([[30, "C"], [40, "D"]])
624 Вызывает m.update({50: "E", 60: "F"})
625 Вызывает m.update(m2)
628 Обновляет items операцией : unreal.ItemsView[int, str] = с m.items()
629 Цикл — for i in items
630   Вызывает local_print(i)
633 Обновляет keys операцией : typing.Iterable[int] = с m.keys()
634 Цикл — for k in keys
635   Вызывает local_print(k)
638 Обновляет values операцией : typing.Iterable[str] = с m.values()
639 Цикл — for v in values
640   Вызывает local_print(v)
643 Обновляет poly операцией : unreal.Map[typing.Union[unreal.Name, str], unreal.Object] = с unreal.Map(unreal.Name, unreal.Object)
644 Записывает в poly["joe"] значение unreal.Actor()
647 Обновляет int_obj_map операцией : unreal.Map[int, typing.Optional[unreal.Object]] = с unreal.Map(int, unreal.Object)
648 Вызывает int_obj_map.__setitem__(0, None)
649 Записывает в int_obj_map[10] значение None
652 Обновляет name_int_map операцией : unreal.Map[typing.Union[str, unreal.Name], int] = с unreal.Map(unreal.Name, int)
653 Вызывает name_int_map.__setitem__("hello", 1)
654 Записывает в name_int_map["hello"] значение 10
```

<a id="sym-2108291"></a>

## test_reflected_types

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 657 · function

```
None test_reflected_types()
```

AST · строки 657–801

```
658 Операция — """ Ensures that UE reflected types are correctly hinted (from reflection). """
661 Обновляет s операцией : unreal.PyTestStruct = с unreal.PyTestStruct(False, 0, 0.0, unreal.PyTestEnum.ONE, "Str", "Name", "Text", unreal.FieldPath(), unreal.FieldPath(), ["StrArray"], {"StrSet"}, {"StrIntMap": 1})
663 Вызывает local_print(s)
665 Записывает в o значение unreal.PyTestTypeHint()
666 Обновляет str_const операцией : str = с unreal.PyTestTypeHint.STR_CONST
667 Обновляет int_const операцией : int = с unreal.PyTestTypeHint.INT_CONST
668 Вызывает local_print(str_const)
669 Вызывает local_print(int_const)
671 Обновляет bool_prop операцией : bool = с o.bool_prop
672 Обновляет bool_retv операцией : bool = с o.check_bool_type_hints(bool_prop)
673 Вызывает local_print(bool_retv)
675 Обновляет int_prop операцией : int = с o.int_prop
676 Обновляет int_retv операцией : int = с o.check_integer_type_hints(int_prop)
677 Вызывает local_print(int_retv)
679 Обновляет float_prop операцией : float = с o.float_prop
680 Обновляет float_retv операцией : float = с o.check_float_type_hints(float_prop, 0.0)
681 Вызывает local_print(float_retv)
683 Обновляет enum_prop операцией : unreal.PyTestEnum = с o.enum_prop
684 Вызывает local_print(enum_prop)
685 Записывает в enum_prop значение unreal.PyTestEnum.ONE
686 Обновляет enum_retv операцией : unreal.PyTestEnum = с o.check_enum_type_hints(enum_prop)
687 Вызывает local_print(enum_retv)
689 Обновляет str_prop операцией : str = с o.string_prop
690 Обновляет str_retv операцией : str = с o.check_string_type_hints(str_prop)
691 Вызывает local_print(str_retv)
693 Обновляет name_prop операцией : unreal.Name = с o.name_prop
694 Обновляет name_retv операцией : unreal.Name = с o.check_name_type_hints(name_prop)
695 Вызывает local_print(name_retv)
696 Записывает в o.name_prop значение "some str"
697 Вызывает o.check_name_type_hints("Hi")
699 Обновляет text_prop операцией : unreal.Text = с o.text_prop
700 Обновляет text_retv операцией : unreal.Text = с o.check_text_type_hints(text_prop)
701 Вызывает local_print(text_retv)
702 Записывает в o.text_prop значение "some str"
703 Вызывает o.check_text_type_hints("Hi")
705 Обновляет field_path_prop операцией : unreal.FieldPath = с o.field_path_prop
706 Обновляет field_path_retv операцией : unreal.FieldPath = с o.check_field_path_type_hints(field_path_prop)
707 Вызывает local_print(field_path_retv)
709 Обновляет struct_prop операцией : unreal.PyTestStruct = с o.struct_prop
710 Обновляет struct_retv операцией : unreal.PyTestStruct = с o.check_struct_type_hints(struct_prop)
711 Вызывает unreal.PyTestObject().func_taking_py_test_struct([True])
712 Вызывает unreal.PyTestObject().func_taking_py_test_struct({"bool": True})
713 Вызывает unreal.PyTestObject().func_taking_py_test_struct({"bool": True, "int": 44, "float": 44.5}.values())
714 Вызывает local_print(struct_retv)
716 Обновляет object_prop операцией : typing.Optional[unreal.PyTestObject] = с o.object_prop
717 Обновляет object_retv операцией : typing.Optional[unreal.PyTestObject] = с o.check_object_type_hints(object_prop)
718 Записывает в o.object_prop значение None
719 Записывает в o.object_prop значение unreal.PyTestChildObject()
720 Вызывает local_print(object_retv)
723 Обновляет py_str_list операцией : typing.List[str] = с ["a", "b", "c"]
724 Обновляет py_str_set операцией : typing.Set[str] = с {"a", "b", "c"}
725 Обновляет py_str_tuple операцией : typing.Tuple[str, str, str] = с ("a", "b", "c")
726 Обновляет py_str_int_dict операцией : typing.Mapping[str, int] = с {"a": 0, "b": 1, "c": 2}
727 Обновляет py_int_str_dict операцией : typing.Mapping[int, str] = с {1: "a", 2: "b", 3: "c"}
728 Обновляет py_obj_list операцией : typing.List[unreal.PyTestObject] = с [unreal.PyTestObject()]
729 Обновляет py_obj_set операцией : typing.Set[unreal.PyTestObject] = с {unreal.PyTestObject()}
730 Обновляет py_int_obj_dict операцией : typing.Mapping[int, unreal.PyTestObject] = с {0: unreal.PyTestObject(), 1: unreal.PyTestObject()}
732 Обновляет string_array операцией : unreal.Array[str] = с o.str_array_prop
733 Обновляет name_array операцией : unreal.Array[unreal.Name] = с unreal.Array(unreal.Name)
734 Обновляет text_array операцией : unreal.Array[unreal.Text] = с unreal.Array(unreal.Text)
735 Обновляет object_array операцией : unreal.Array[unreal.Object] = с unreal.Array(unreal.Object)
736 Обновляет array_retv операцией : unreal.Array[unreal.Text] = с o.check_array_type_hints(string_array, name_array, text_array, object_array)
737 Вызывает local_print(array_retv)
739 Вызывает o.name_array_prop.append(unreal.Name("foo"))
740 Записывает в o.name_array_prop значение name_array
742 Вызывает o.text_array_prop.append(unreal.Text("foo"))
743 Записывает в o.text_array_prop значение text_array
745 Вызывает o.object_array_prop.append(None)
747 Вызывает o.check_array_type_hints(py_str_tuple, py_str_tuple, py_str_tuple, py_obj_list)
749 Вызывает o.check_array_type_hints(py_str_list, py_str_list, py_str_list, py_obj_list)
751 Вызывает o.check_array_type_hints(py_str_int_dict.keys(), py_str_int_dict.keys(), py_str_int_dict.keys(), py_int_obj_dict.values())
753 Вызывает o.check_array_type_hints(py_str_set, py_str_set, py_str_set, py_obj_set)
755 Вызывает o.check_array_type_hints([], set(), [], [])
757 Обновляет string_set операцией : unreal.Set[str] = с o.set_prop
758 Обновляет name_set операцией : unreal.Set[unreal.Name] = с unreal.Set(unreal.Name)
759 Обновляет object_set операцией : unreal.Set[unreal.Object] = с unreal.Set(unreal.Object)
760 Обновляет set_retv операцией : unreal.Set[unreal.Name] = с o.check_set_type_hints(string_set, name_set, object_set)
761 Вызывает local_print(set_retv)
763 Вызывает o.check_set_type_hints(py_str_set, py_str_set, py_obj_set)
765 Вызывает o.check_set_type_hints(py_str_list, py_str_list, py_obj_list)
767 Вызывает o.check_set_type_hints(py_str_int_dict.keys(), py_str_int_dict.keys(), py_int_obj_dict.values())
769 Вызывает o.check_set_type_hints([], set(), [])
771 Обновляет int_str_map операцией : unreal.Map[int, str] = с o.map_prop
772 Обновляет int_name_map операцией : unreal.Map[int, unreal.Name] = с unreal.Map(int, unreal.Name)
773 Обновляет int_text_map операцией : unreal.Map[int, unreal.Text] = с unreal.Map(int, unreal.Text)
774 Обновляет int_obj_map операцией : unreal.Map[int, unreal.Object] = с unreal.Map(int, unreal.Object)
775 Обновляет map_retv операцией : unreal.Map[str, typing.Optional[unreal.Object]] = с o.check_map_type_hints(int_str_map, int_name_map, int_text_map, int_obj_map)
776 Вызывает local_print(map_retv)
778 Вызывает o.check_map_type_hints(py_int_str_dict, py_int_str_dict, py_int_str_dict, py_int_obj_dict)
780 Вызывает o.check_map_type_hints([(1, "A"), (2, "B")], [(1, "A"), (2, "B")], [(1, "A"), (2, "B")], py_int_obj_dict)
782 Вызывает o.check_map_type_hints([[1, "A"], [2, "B"]], [[1, "A"], [2, "B"]], [[1, "A"], [2, "B"]], py_int_obj_dict)
784 Вызывает o.check_map_type_hints({}, {}, {}, {})
785 Вызывает o.check_map_type_hints([[1, "A"], [2, "B"]], [[1, "A"], [2, "B"]], [[1, "A"], [2, "B"]], {2: None})
787 Записывает в delegate_callable значение DelegateCallable()
788 Обновляет delegate_prop операцией : unreal.PyTestDelegate = с o.delegate_prop
789 Обновляет delegate_retv операцией : unreal.PyTestDelegate = с o.check_delegate_type_hints(delegate_prop)
790 Если not delegate_retv.is_bound()
791   Вызывает delegate_prop.bind_callable(delegate_callable.delegate_callback)
792 Вызывает delegate_prop.unbind()
794 Обновляет multicast_delegate_prop операцией : unreal.PyTestMulticastDelegate = с o.multicast_delegate_prop
795 Записывает в o.multicast_delegate_prop значение unreal.PyTestMulticastDelegate()
796 Записывает в o.multicast_delegate_prop значение multicast_delegate_prop
798 Обновляет bool_retv операцией : bool = с unreal.PyTestTypeHint.check_static_function(True, 0, 0.1, "")
799 Обновляет tuple_retv операцией : typing.Tuple[int, str] = с unreal.PyTestTypeHint.check_tuple_return_type("foo")
800 Вызывает local_print(bool_retv)
801 Вызывает local_print(tuple_retv)
```

<a id="sym-2108292"></a>

## test_core_module

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 804 · function

```
None test_core_module()
```

AST · строки 804–813

```
805 Операция — """ 
    This function is here to remind that some types are defines in unreal_core.py and are
    pulled in the stub file, for example uclass(), ustruct(), uenum(), uvalue(), uproperty(),
    ufunction() are methods defined in that file. They are not hinted yet because hint
    could not be turned off. Ideally, that file will be manually hinted once we set a minimum
    Python version of 3.9. Currently, user are free to recompile the engine against a 3.x
    version.
    """
813 Операция — pass
```

<a id="sym-2108293"></a>

## test_slow_task

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 816 · function

```
None test_slow_task()
```

AST · строки 816–833

```
817 Операция — """ Ensure the manually hinted SlowTask API is correctly hinted (In PyCore.cpp). """
818 Обновляет total_work операцией : int = с 5
819 Обновляет work_per_frame операцией : float = с 1.0
820 Присваивание — task: unreal.ScopedSlowTask
821 В контексте — with unreal.ScopedSlowTask(work=total_work, desc="Testing Hinting") as task
822   Вызывает task.make_dialog(can_cancel=True, allow_in_pie=False)
823   Цикл — for _ in range(total_work)
824     Если task.should_cancel()
825       Выходит из ближайшего цикла или switch — break
826     Вызывает task.enter_progress_frame(work_per_frame, "Doing some work...")
828 В контексте — with unreal.ScopedSlowTask(total_work, "Testing Hinting") as task
829   Вызывает task.make_dialog_delayed(1.0, can_cancel=True, allow_in_pie=False)
830   Цикл — for _ in range(total_work)
831     Если task.should_cancel()
832       Выходит из ближайшего цикла или switch — break
833     Вызывает task.enter_progress_frame(work=work_per_frame, desc="Doing some work...")
```

<a id="sym-2108294"></a>

## test_py_core_methods

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 836 · function

```
None test_py_core_methods()
```

AST · строки 836–971

```
837 Операция — """ Ensure the methods manually hinted in PyCore.cpp are correctly hinted. """
840 Вызывает unreal.log(0)
841 Вызывает unreal.log("msg")
842 Вызывает unreal.log((0, 1, 2))
845 Вызывает unreal.AutomationLibrary.add_expected_log_error(str(1), 1, True)
846 Вызывает unreal.log_warning(1)
847 Вызывает unreal.AutomationLibrary.add_expected_log_error("msg", 1, True)
848 Вызывает unreal.log_warning("msg")
849 Вызывает unreal.AutomationLibrary.add_expected_log_error("0, 1, 2", 1, False)
850 Вызывает unreal.log_warning([0, 1, 2])
853 Вызывает unreal.AutomationLibrary.add_expected_log_error(str(42), 1, True)
854 Вызывает unreal.log_error(42)
855 Вызывает unreal.AutomationLibrary.add_expected_log_error("msg", 1, True)
856 Вызывает unreal.log_error("msg")
857 Вызывает unreal.AutomationLibrary.add_expected_log_error(".a.: 10, .b.: 20", 1, False)
858 Вызывает unreal.log_error({"a": 10, "b": 20})
861 Вызывает unreal.log_flush()
864 Записывает в module_name значение "core"
865 Вызывает unreal.reload(module_name)
866 Вызывает unreal.load_module(module_name)
869 Обновляет valid_obj операцией : unreal.PyTestObject = с unreal.new_object(unreal.PyTestObject.static_class(), None, "MyObject", None)
870 Вызывает local_print(valid_obj)
873 Вызывает unreal.AutomationLibrary.add_expected_log_error("Failed to load '/Game/AAAA/ActorBP': Can't find file.", 0, False)
874 Вызывает unreal.log_warning("[FAKE] Failed to load '/Game/AAAA/ActorBP': Can't find file.")
875 Вызывает unreal.AutomationLibrary.add_expected_log_error("Failed to find object 'Object /Game/AAAA/ActorBP.ActorBP'", 0, False)
876 Вызывает unreal.log_warning("[FAKE] Failed to find object 'Object /Game/AAAA/ActorBP.ActorBP'")
879 Обновляет loaded_object операцией : typing.Optional[unreal.Object] = с unreal.load_object(None, "/Game/AAAA/ActorBP.ActorBP", unreal.Object.static_class())
880 Вызывает local_print(loaded_object)
881 Обновляет found_object операцией : typing.Optional[unreal.Object] = с unreal.find_object(None, "/Game/AAAA/ActorBP.ActorBP", unreal.Object.static_class())
882 Вызывает local_print(found_object)
885 Обновляет loaded_class операцией : typing.Optional[unreal.Class] = с unreal.load_class(None, "Blueprint'/Game/AAAA/ActorBP.ActorBP_C'")
886 Вызывает local_print(loaded_class)
889 Обновляет loaded_asset операцией : typing.Optional[unreal.Blueprint] = с unreal.load_asset("/Game/AAAA/ActorBP.ActorBP", unreal.Blueprint.static_class(), follow_redirectors=True)
890 Вызывает local_print(loaded_asset)
891 Обновляет found_asset операцией : typing.Optional[unreal.Blueprint] = с unreal.find_asset("/Game/AAAA/ActorBP.ActorBP", unreal.Blueprint.static_class(), follow_redirectors=True)
892 Вызывает local_print(found_asset)
895 Обновляет loaded_pkg операцией : typing.Optional[unreal.Package] = с unreal.load_package("/Game/AAAA/ActorBP")
896 Вызывает local_print(loaded_pkg)
897 Обновляет found_pkg операцией : typing.Optional[unreal.Package] = с unreal.find_package("/Game/AAAA/ActorBP")
898 Вызывает local_print(found_pkg)
901 Обновляет cdo операцией : typing.Optional[unreal.PyTestObject] = с unreal.get_default_object(unreal.PyTestObject.static_class())
902 Вызывает local_print(cdo)
905 Вызывает unreal.purge_object_references(unreal.PyTestObject(), include_inners=True)
909 Вызывает unreal.generate_enum(unreal.PyTestEnum)
910 Вызывает unreal.generate_struct(unreal.PyTestStruct)
911 Вызывает unreal.generate_class(unreal.PyTestObject)
914 Обновляет cls_type операцией : type = с unreal.get_type_from_class(unreal.PyTestObject.static_class())
915 Вызывает local_print(cls_type)
916 Обновляет struct_type операцией : type = с unreal.get_type_from_struct(unreal.PyTestStruct.static_struct())
917 Вызывает local_print(struct_type)
918 Обновляет enum_type операцией : type = с unreal.get_type_from_enum(unreal.PyTestEnum.static_enum())
919 Вызывает local_print(enum_type)
922 Вложенное определение — def shutdown_callback() -> None:
924 Записывает в opaque_handle значение unreal.register_python_shutdown_callback(shutdown_callback)
925 Вызывает unreal.unregister_python_shutdown_callback(opaque_handle)
928 Вызывает unreal.AutomationLibrary.add_expected_log_error("Failed to find string table entry for '/Game/AAAA/StrTable' 'Foo'. Did you forget to add a string table redirector?", 0, False)
929 Вызывает unreal.log_warning("[FAKE] Failed to find string table entry for '/Game/AAAA/StrTable' 'Foo'. Did you forget to add a string table redirector?")
930 Обновляет found_text операцией : unreal.Text = с unreal.LOCTABLE("/Game/AAAA/StrTable", "Foo")
931 Вызывает local_print(found_text)
932 Обновляет loc_text операцией : unreal.Text = с unreal.NSLOCTEXT("MyNamespace", "NewKey2", "NewKeyValue")
933 Вызывает local_print(loc_text)
936 Обновляет editor_runtime операцией : bool = с unreal.is_editor()
937 Вызывает local_print(editor_runtime)
940 Обновляет path операцией : str = с unreal.get_interpreter_executable_path()
941 Вызывает local_print(path)
944 Записывает в object_it значение unreal.ObjectIterator(unreal.PyTestObject)
945 Присваивание — visited_obj: unreal.PyTestObject
946 Цикл — for visited_obj in object_it
947   Вызывает local_print(visited_obj)
950 Записывает в static_mesh_it значение unreal.ObjectIterator(unreal.StaticMesh.static_class())
951 Присваивание — visited_mesh_object: unreal.StaticMesh
952 Цикл — for visited_mesh_object in static_mesh_it
953   Вызывает local_print(visited_mesh_object)
956 Записывает в class_it значение unreal.ClassIterator(unreal.StaticMeshActor)
957 Присваивание — visited_class: unreal.Class
958 Цикл — for visited_class in class_it
959   Вызывает local_print(visited_class)
962 Записывает в struct_it значение unreal.StructIterator(unreal.PyTestStruct)
963 Присваивание — visited_script_struct: unreal.ScriptStruct
964 Цикл — for visited_script_struct in struct_it
965   Вызывает local_print(visited_script_struct)
968 Записывает в type_it значение unreal.TypeIterator(unreal.PyTestObject)
969 Присваивание — visited_type: type
970 Цикл — for visited_type in type_it
971   Вызывает local_print(visited_type)
```

<a id="sym-2108295"></a>

## test_py_core_methods::shutdown_callback

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 922 · function

```
None test_py_core_methods::shutdown_callback()
```

AST · строки 922–923

```
923 Вызывает local_print("goodbye!")
```

<a id="sym-2108296"></a>

## test_py_editor_methods

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 974 · function

```
None test_py_editor_methods()
```

AST · строки 974–986

```
975 Операция — """ Ensure the methods manually hinted in PyEditor.cpp are correctly hinted. """
976 Обновляет engine_ss1 операцией : typing.Optional[unreal.EngineSubsystem] = с unreal.get_engine_subsystem(unreal.SubobjectDataSubsystem)
977 Вызывает local_print(engine_ss1)
978 Обновляет engine_ss2 операцией : typing.Optional[unreal.EngineSubsystem] = с unreal.get_engine_subsystem(unreal.SubobjectDataSubsystem.static_class())
979 Вызывает local_print(engine_ss2)
980 Обновляет editor_ss1 операцией : typing.Optional[unreal.EditorSubsystem] = с unreal.get_editor_subsystem(unreal.EditorActorSubsystem)
981 Вызывает local_print(editor_ss1)
982 Обновляет editor_ss2 операцией : typing.Optional[unreal.EditorSubsystem] = с unreal.get_editor_subsystem(unreal.EditorActorSubsystem.static_class())
983 Вызывает local_print(editor_ss2)
985 В контексте — with unreal.ScopedEditorTransaction(desc="My Transaction")
986   Вызывает local_print("do something")
```

<a id="sym-2108297"></a>

## test_py_slate_methods

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 989 · function

```
None test_py_slate_methods()
```

AST · строки 989–1011

```
990 Вложенное определение — def tick_callable(dt: float) -> None:
994 Обновляет pre_tick_handle операцией : object = с unreal.register_slate_pre_tick_callback(tick_callable)
995 Обновляет post_tick_handle операцией : object = с unreal.register_slate_post_tick_callback(tick_callable)
996 Вызывает unreal.unregister_slate_pre_tick_callback(pre_tick_handle)
997 Вызывает unreal.unregister_slate_post_tick_callback(post_tick_handle)
1000 Записывает в o значение unreal.PyTestTypeHint()
1001 Вызывает o.slate_tick_delegate.bind_callable(tick_callable)
1002 Записывает в pre_tick_handle значение unreal.register_slate_pre_tick_callback(o.slate_tick_delegate)
1003 Записывает в post_tick_handle значение unreal.register_slate_post_tick_callback(o.slate_tick_delegate)
1004 Вызывает unreal.unregister_slate_pre_tick_callback(pre_tick_handle)
1005 Вызывает unreal.unregister_slate_post_tick_callback(post_tick_handle)
1006 Вызывает o.slate_tick_delegate.unbind()
1009 Если o.slate_tick_delegate.is_bound()
1010   Обновляет opaque_window_handle операцией : object = с 0
1011   Вызывает unreal.parent_external_window_to_slate(opaque_window_handle, unreal.SlateParentWindowSearchMethod.ACTIVE_WINDOW)
```

<a id="sym-2108298"></a>

## test_py_slate_methods::tick_callable

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 990 · function

```
None test_py_slate_methods::tick_callable(dt: float)
```

AST · строки 990–991

```
991 Вызывает local_print(dt)
```

<a id="sym-2108299"></a>

## test_py_engine_methods

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 1014 · function

```
None test_py_engine_methods()
```

AST · строки 1014–1050

```
1016 Обновляет asset_subsystem операцией : typing.Optional[unreal.EditorAssetSubsystem] = с unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
1017 Если asset_subsystem is not None and asset_subsystem.does_asset_exist("/Game/AAAA/MyEnum")
1018   Записывает в from_str значение unreal.get_blueprint_generated_types("/Game/AAAA/MyEnum")
1019   Вызывает local_print(from_str)
1021   Записывает в from_list значение unreal.get_blueprint_generated_types(["/Game/AAAA/MyEnum"])
1022   Вызывает local_print(from_list)
1024   Записывает в from_set значение unreal.get_blueprint_generated_types({"/Game/AAAA/MyEnum"})
1025   Вызывает local_print(from_set)
1027   Записывает в from_tuple значение unreal.get_blueprint_generated_types(("/Game/AAAA/MyEnum",))
1028   Вызывает local_print(from_tuple)
1030   Записывает в from_iterable значение unreal.get_blueprint_generated_types({"/Game/AAAA/MyEnum": 0}.keys())
1031   Вызывает local_print(from_iterable)
1034 Обновляет editor_subsystem операцией : typing.Optional[unreal.UnrealEditorSubsystem] = с unreal.get_editor_subsystem(unreal.UnrealEditorSubsystem)
1035 Если editor_subsystem is not None
1036   Обновляет world операцией : typing.Optional[unreal.World] = с editor_subsystem.get_editor_world()
1037   Если world
1038     Обновляет actor_it операцией : unreal.ActorIterator = с unreal.ActorIterator(world)
1039     Цикл — for actor in actor_it
1040       Вызывает local_print(actor)
1043     Обновляет selected_actor_it операцией : unreal.SelectedActorIterator = с unreal.SelectedActorIterator(world, unreal.StaticMeshActor)
1044     Присваивание — static_mesh_actor: unreal.StaticMeshActor
1045     Цикл — for static_mesh_actor in selected_actor_it
1046       Вызывает local_print(static_mesh_actor)
1048 Вызывает unreal.ValueDef(3, {"DisplayName": "Simple Value"})
1049 Вызывает unreal.PropertyDef(int, {"DisplayName": "Simple Prop"}, None, None)
1050 Вызывает unreal.FunctionDef(unreal.log, {"DisplayName": "Simple Func"}, None, None, None, None, None, None, None)
```

<a id="sym-2108300"></a>

## test_fixed_array_hints

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 1056 · function

```
unreal.FixedArray[str] test_fixed_array_hints(a: unreal.FixedArray[int])
```

AST · строки 1056–1058

```
1057 Вызывает local_print(a)
1058 Возвращает unreal.FixedArray.cast(str, ["A", "B", "C"])
```

<a id="sym-2108301"></a>

## test_array_hints

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 1061 · function

```
unreal.Array[str] test_array_hints(a: unreal.Array[int])
```

AST · строки 1061–1063

```
1062 Вызывает local_print(a)
1063 Возвращает unreal.Array.cast(str, ["A", "B", "C"])
```

<a id="sym-2108302"></a>

## test_set_hints

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 1066 · function

```
unreal.Set[str] test_set_hints(s: unreal.Set[int])
```

AST · строки 1066–1068

```
1067 Вызывает local_print(s)
1068 Возвращает unreal.Set.cast(str, {"A", "B", "C"})
```

<a id="sym-2108303"></a>

## test_map_hints

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_type_hints.py, строка 1071 · function

```
unreal.Map[int,str] test_map_hints(m: unreal.Map[int, str])
```

AST · строки 1071–1073

```
1072 Вызывает local_print(m)
1073 Возвращает unreal.Map.cast(int, str, {0:"A", 1:"B"})
```

<a id="sym-2108304"></a>

## _log_error

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 5 · function

```
_log_error(error)
```

AST · строки 5–7

```
6 Операция — import traceback
7 Вызывает unreal.log_error("{0}\n\t{1}".format(error, "\t".join(traceback.format_stack())))
```

<a id="sym-2108305"></a>

## func_blueprint_implementable

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 12 · function

```
func_blueprint_implementable(self, value)
```

AST · строки 12–13

```
13 Возвращает value * 2
```

<a id="sym-2108306"></a>

## func_blueprint_implementable_packed_getter

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 15 · function

```
func_blueprint_implementable_packed_getter(self)
```

AST · строки 15–16

```
16 Возвращает None
```

<a id="sym-2108307"></a>

## func_blueprint_native

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 18 · function

```
func_blueprint_native(self, value)
```

AST · строки 18–19

```
19 Возвращает value * 4
```

<a id="sym-2108308"></a>

## func_blueprint_native_ref

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 21 · function

```
func_blueprint_native_ref(self, struct)
```

AST · строки 21–24

```
22 Обновляет struct.int операцией *= с 4
23 Записывает в struct.string значение "wooble"
24 Возвращает struct
```

<a id="sym-2108309"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 36 · function

```
__init__(self)
```

AST · строки 36–41

```
37 Записывает в self.callback_count значение 0
38 Записывает в self.last_str_arg значение ""
39 Записывает в self.last_int_arg значение 0
40 Обновляет self.last_struct_arg операцией : unreal.PyTestStruct = с None
41 Обновляет self.last_vector_arg операцией : unreal.Vector2D = с None
```

<a id="sym-2108310"></a>

## multicast_callback_method

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 43 · function

```
multicast_callback_method(self, str_param: str)
```

AST · строки 43–45

```
44 Обновляет self.callback_count операцией += с 1
45 Записывает в self.last_str_arg значение str_param
```

<a id="sym-2108311"></a>

## callback_method

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 47 · function

```
callback_method(self, int_value: int)
```

AST · строки 47–50

```
48 Обновляет self.callback_count операцией += с 1
49 Записывает в self.last_int_arg значение int_value
50 Возвращает self.callback_count
```

<a id="sym-2108312"></a>

## on_struct_delegate

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 52 · function

```
None on_struct_delegate(self, item: unreal.PyTestStruct)
```

AST · строки 52–56

```
53 Обновляет self.callback_count операцией += с 1
54 Если type(item) != unreal.PyTestStruct
55   Вызывает _log_error("Delegate callbable  received the wrong type. Expected a PyTestStruct.")
56 Записывает в self.last_struct_arg значение item
```

<a id="sym-2108313"></a>

## on_vector_delegate

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 58 · function

```
None on_vector_delegate(self, item: unreal.Vector2D)
```

AST · строки 58–62

```
59 Обновляет self.callback_count операцией += с 1
60 Если type(item) != unreal.Vector2D
61   Вызывает _log_error("Delegate callbable received the wrong type. Expected a Vector2D.")
62 Записывает в self.last_vector_arg значение item
```

<a id="sym-2108314"></a>

## _compare_value

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 65 · function

```
_compare_value(val, other, inverse=False)
```

AST · строки 65–71

```
66 Если inverse
67   Если val == other
68     Вызывает _log_error("Value was '{0}' but it wasn't supposed to be!".format(other))
69 Иначе
70   Если val != other
71     Вызывает _log_error("Value was '{0}' but '{1}' was expected!".format(val, other))
```

<a id="sym-2108315"></a>

## _compare_property_value

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 73 · function

```
_compare_property_value(obj, other, prop_name, inverse=False)
```

AST · строки 73–81

```
74 Записывает в obj_value значение getattr(obj, prop_name)
75 Записывает в other_value значение getattr(other, prop_name)
76 Если inverse
77   Если obj_value == other_value
78     Вызывает _log_error("Property '{0}' has the value '{1}' but it wasn't supposed to!".format(prop_name, other_value))
79 Иначе
80   Если obj_value != other_value
81     Вызывает _log_error("Property '{0}' has the value '{1}' but '{2}' was expected!".format(prop_name, other_value, obj_value))
```

<a id="sym-2108316"></a>

## _compare_common_properties

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 83 · function

```
_compare_common_properties(obj, other, inverse=False)
```

AST · строки 83–97

```
84 Вызывает _compare_property_value(obj, other, "bool", inverse)
85 Вызывает _compare_property_value(obj, other, "int", inverse)
86 Вызывает _compare_property_value(obj, other, "float", inverse)
87 Вызывает _compare_property_value(obj, other, "enum", inverse)
88 Вызывает _compare_property_value(obj, other, "string", inverse)
89 Вызывает _compare_property_value(obj, other, "name", inverse)
90 Вызывает _compare_property_value(obj, other, "text", inverse)
91 Вызывает _compare_property_value(obj, other, "field_path", inverse)
92 Вызывает _compare_property_value(obj, other, "struct_field_path", inverse)
93 Вызывает _compare_property_value(obj, other, "string_array", inverse)
94 Вызывает _compare_property_value(obj, other, "string_set", inverse)
95 Вызывает _compare_property_value(obj, other, "string_int_map", inverse)
96 Вызывает _compare_property_value(obj, other, "optional_int", inverse)
97 Вызывает _compare_property_value(obj, other, "optional_string", inverse)
```

<a id="sym-2108317"></a>

## _test_set_value

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 99 · function

```
_test_set_value(obj, prop_name, value)
```

AST · строки 99–103

```
100 Вызывает setattr(obj, prop_name, value)
101 Записывает в cur_value значение getattr(obj, prop_name)
102 Если cur_value != value
103   Вызывает _log_error("Property '{0}' on '{1}' has the value '{2}' but '{3}' was expected!".format(prop_name, type(obj).__name__, cur_value, value))
```

<a id="sym-2108318"></a>

## _test_common_properties

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 105 · function

```
_test_common_properties(obj)
```

AST · строки 105–119

```
106 Вызывает _test_set_value(obj, "bool", True)
107 Вызывает _test_set_value(obj, "int", 10)
108 Вызывает _test_set_value(obj, "float", 100)
109 Вызывает _test_set_value(obj, "enum", unreal.PyTestEnum.TWO)
110 Вызывает _test_set_value(obj, "string", "Hello World!")
111 Вызывает _test_set_value(obj, "name", "Hello World!")
112 Вызывает _test_set_value(obj, "text", "Hello World!")
113 Вызывает _test_set_value(obj, "field_path", unreal.FieldPath("/Script/PythonScriptPlugin.PyTestStruct:StringArray"))
114 Вызывает _test_set_value(obj, "struct_field_path", unreal.FieldPath.cast("/Script/PythonScriptPlugin.PyTestObject:Struct"))
115 Вызывает _test_set_value(obj, "string_array", ["One", "Two"])
116 Вызывает _test_set_value(obj, "string_set", ["One", "Two"])
117 Вызывает _test_set_value(obj, "string_int_map", {"One":1, "Two":2})
118 Вызывает _test_set_value(obj, "optional_int", 10)
119 Вызывает _test_set_value(obj, "optional_string", "Hello World!")
```

<a id="sym-2108319"></a>

## _test_object_properties

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 121 · function

```
_test_object_properties(obj)
```

AST · строки 121–177

```
122 Вызывает _test_common_properties(obj)
123 Вызывает _test_common_properties(obj.struct)
124 Вызывает _test_common_properties(obj.child_struct)
126 Если obj.delegate
127   Вызывает _log_error("Property 'delegate' on '{0}' is bound when it should be unbound!".format(type(obj).__name__))
128 Вызывает obj.delegate.bind_function(obj, "delegate_property_callback")
129 Если not obj.delegate
130   Вызывает _log_error("Property 'delegate' on '{0}' is unbound when it should be bound!".format(type(obj).__name__))
131 Если obj.delegate
132   Вызывает _compare_value(obj.delegate(obj.int), 10)
133 Вызывает obj.delegate.unbind()
134 Если obj.delegate
135   Вызывает _log_error("Property 'delegate' on '{0}' is bound when it should be unbound!".format(type(obj).__name__))
137 Если obj.delegate
138   Вызывает _log_error("Property 'delegate' on '{0}' is bound when it should be unbound!".format(type(obj).__name__))
139 Вызывает obj.delegate.bind_callable(lambda value : value * 2)
140 Если not obj.delegate
141   Вызывает _log_error("Property 'delegate' on '{0}' is unbound when it should be bound!".format(type(obj).__name__))
142 Если obj.delegate
143   Вызывает _compare_value(obj.delegate(obj.int), 20)
144 Вызывает obj.delegate.unbind()
145 Если obj.delegate
146   Вызывает _log_error("Property 'delegate' on '{0}' is bound when it should be unbound!".format(type(obj).__name__))
148 Если obj.multicast_delegate
149   Вызывает _log_error("Property 'multicast_delegate' on '{0}' is bound when it should be unbound!".format(type(obj).__name__))
150 Вызывает obj.multicast_delegate.add_function(obj, "multicast_delegate_property_callback")
151 Если not obj.multicast_delegate
152   Вызывает _log_error("Property 'multicast_delegate' on '{0}' is unbound when it should be bound!".format(type(obj).__name__))
153 Если obj.multicast_delegate
154   Вызывает obj.multicast_delegate(obj.string)
155 Вызывает obj.multicast_delegate.clear()
156 Если obj.multicast_delegate
157   Вызывает _log_error("Property 'multicast_delegate' on '{0}' is bound when it should be unbound!".format(type(obj).__name__))
160 Вызывает obj.multicast_delegate.clear()
161 Записывает в cb значение PyTestDelegateCallableTest()
162 Вызывает obj.multicast_delegate.add_callable(cb.multicast_callback_method)
163 Если not obj.multicast_delegate
164   Вызывает _log_error("Property 'multicast_delegate' on '{0}' is unbound when it should be bound!".format(type(obj).__name__))
165 Если obj.multicast_delegate
166   Вызывает obj.multicast_delegate(obj.string)
167   Вызывает _compare_value(cb.callback_count, 1)
168 Вызывает obj.multicast_delegate.remove_callable(cb.multicast_callback_method)
169 Если obj.multicast_delegate
170   Вызывает _log_error("Property 'multicast_delegate' on '{0}' is bound when it should be unbound!".format(type(obj).__name__))
172 Цикл — for s in obj.struct_array
173   Вызывает _test_common_properties(s)
174 Вызывает _compare_common_properties(obj, obj.struct)
176 Цикл — for s in obj.struct_array
177   Вызывает _compare_common_properties(obj, s, True)
```

<a id="sym-2108320"></a>

## _test_object_methods

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 179 · function

```
_test_object_methods(obj)
```

AST · строки 179–183

```
180 Вызывает obj.func_taking_py_test_struct(unreal.PyTestStruct())
181 Вызывает obj.func_taking_py_test_struct(unreal.PyTestChildStruct())
182 Вызывает obj.func_taking_py_test_child_struct(unreal.PyTestChildStruct())
183 Вызывает obj.func_taking_field_path(unreal.FieldPath())
```

<a id="sym-2108321"></a>

## _test_object_method_overrides

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 185 · function

```
_test_object_method_overrides(obj, expected_bp_val, expected_native_val, expected_native_str)
```

AST · строки 185–205

```
186 Записывает в s значение unreal.PyTestStruct()
187 Записывает в s.int значение 10
188 Записывает в s.string значение "testing"
190 Вызывает _compare_value(obj.func_blueprint_implementable(10), expected_bp_val)
191 Вызывает _compare_value(obj.call_func_blueprint_implementable(10), expected_bp_val)
193 Вызывает _compare_value(obj.func_blueprint_implementable_packed_getter(), None)
194 Вызывает _compare_value(obj.call_func_blueprint_implementable_packed_getter(), None)
196 Вызывает _compare_value(obj.func_blueprint_native(10), expected_native_val)
197 Вызывает _compare_value(obj.call_func_blueprint_native(10), expected_native_val)
199 Записывает в rs значение obj.func_blueprint_native_ref(s)
200 Вызывает _compare_value(rs.int, expected_native_val)
201 Вызывает _compare_value(rs.string, expected_native_str)
203 Записывает в rs значение obj.call_func_blueprint_native_ref(s)
204 Вызывает _compare_value(rs.int, expected_native_val)
205 Вызывает _compare_value(rs.string, expected_native_str)
```

<a id="sym-2108322"></a>

## _test_object_method_interfaces

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 207 · function

```
_test_object_method_interfaces(obj)
```

AST · строки 207–210

```
208 Вызывает _compare_value(obj.func_interface(100), 100)
209 Вызывает _compare_value(obj.func_interface_child(100), 100)
210 Вызывает _compare_value(obj.func_interface_other(100), 100)
```

<a id="sym-2108323"></a>

## _test_struct_extension_methods

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 212 · function

```
_test_struct_extension_methods(s)
```

AST · строки 212–239

```
213 Вызывает _test_set_value(s, "int", 0)
214 Вызывает s.add_int(10)
215 Вызывает _compare_value(s.int, 10)
216 Обновляет s операцией += с 10
217 Вызывает _compare_value(s.int, 20)
219 Вызывает _test_set_value(s, "float", 0.0)
220 Вызывает s.add_float(10.0)
221 Вызывает _compare_value(s.float, 10.0)
222 Обновляет s операцией += с 10.0
223 Вызывает _compare_value(s.float, 20.0)
225 Вызывает _test_set_value(s, "string", "")
226 Вызывает s.add_str("Foo")
227 Вызывает _compare_value(s.string, "Foo")
228 Обновляет s операцией += с "Bar"
229 Вызывает _compare_value(s.string, "FooBar")
231 Вызывает s.set_bool_mutable()
232 Вызывает _compare_value(s.bool_mutable, True)
233 Вызывает s.clear_bool_mutable()
234 Вызывает _compare_value(s.bool_mutable, False)
236 Вызывает s.set_bool_mutable_via_ref()
237 Вызывает _compare_value(s.bool_mutable, True)
238 Вызывает s.clear_bool_mutable_via_ref()
239 Вызывает _compare_value(s.bool_mutable, False)
```

<a id="sym-2108324"></a>

## _test_list_api

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 241 · function

```
_test_list_api(l)
```

AST · строки 241–264

```
242 Вызывает _compare_value(len(l), 2)
243 Вызывает _compare_value(l[0], "one")
244 Вызывает _compare_value(l[1], "two")
245 Вызывает l.append("three")
246 Вызывает _compare_value(l[2], "three")
247 Записывает в l[2] значение "three?"
248 Вызывает _compare_value(l[2], "three?")
249 Вызывает _compare_value(l.count("three?"), 1)
250 Вызывает _compare_value("three?" in l, True)
251 Вызывает l.remove("three?")
252 Вызывает _compare_value(l.count("three?"), 0)
253 Вызывает _compare_value("three?" in l, False)
254 Вызывает l.pop()
255 Вызывает _compare_value("two" in l, False)
256 Вызывает l.insert(1, "two")
257 Вызывает _compare_value(l.index("two"), 1)
258 Вызывает l.extend(["three", "four"])
259 Вызывает _compare_value(l[2], "three")
260 Вызывает _compare_value(l[3], "four")
261 Вызывает l.reverse()
262 Вызывает _compare_value(l[0], "four")
263 Вызывает l.sort()
264 Вызывает _compare_value(l[1], "one")
```

<a id="sym-2108325"></a>

## _test_enum_type

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 266 · function

```
_test_enum_type()
```

AST · строки 266–278

```
267 Вызывает _compare_value(unreal.PyTestEnum.ONE.name, "ONE")
268 Вызывает _compare_value(unreal.PyTestEnum.ONE.value, 0)
269 Вызывает _compare_value(unreal.PyTestEnum.ONE.get_display_name(), "Says One but my value is Zero")
270 Вызывает _compare_value(unreal.PyTestEnum.TWO.name, "TWO")
271 Вызывает _compare_value(unreal.PyTestEnum.TWO.value, 1)
272 Вызывает _compare_value(unreal.PyTestEnum.TWO.get_display_name(), "Two")
273 Вызывает _compare_value(PyTestColor.RED.name, "RED")
274 Вызывает _compare_value(PyTestColor.RED.value, 1)
275 Вызывает _compare_value(PyTestColor.RED.get_display_name(), "Red (255, 0, 0)")
276 Вызывает _compare_value(PyTestColor.BLUE.name, "BLUE")
277 Вызывает _compare_value(PyTestColor.BLUE.value, 3)
278 Вызывает _compare_value(PyTestColor.BLUE.get_display_name(), "BLUE")
```

<a id="sym-2108326"></a>

## _test_array_type

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 280 · function

```
_test_array_type()
```

AST · строки 280–284

```
281 Записывает в p значение ["one", "two"]
282 Записывает в u значение unreal.Array.cast(str, p)
283 Вызывает _test_list_api(p)
284 Вызывает _test_list_api(u)
```

<a id="sym-2108327"></a>

## _test_set_api

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 286 · function

```
_test_set_api(s)
```

AST · строки 286–311

```
287 Вызывает _compare_value(len(s), 2)
288 Вызывает _compare_value("one" in s, True)
289 Вызывает _compare_value("two" in s, True)
290 Вызывает _compare_value("three" in s, False)
291 Вызывает s.add("three")
292 Вызывает _compare_value("three" in s, True)
293 Вызывает s.remove("three")
294 Вызывает _compare_value("three" in s, False)
295 Вызывает s.pop()
296 Вызывает _compare_value(len(s), 1)
297 Вызывает s.clear()
298 Вызывает _compare_value(len(s), 0)
299 Вызывает s.add("one")
300 Вызывает s.add("two")
301 Вызывает s.add("three")
302 Вызывает _compare_value(s.difference(set(["one", "four"])), set(["two", "three"]))
303 Вызывает _compare_value(s.intersection(set(["one", "four"])), set(["one"]))
304 Вызывает _compare_value(s.symmetric_difference(set(["one", "four"])), set(["two", "three", "four"]))
305 Вызывает _compare_value(s.union(set(["one", "four"])), set(["one", "two", "three", "four"]))
306 Вызывает _compare_value(s.isdisjoint(set(["four"])), True)
307 Вызывает _compare_value(s.isdisjoint(set(["one", "four"])), False)
308 Вызывает _compare_value(s.issubset(set(["one", "two", "three", "four"])), True)
309 Вызывает _compare_value(s.issubset(set(["one", "four"])), False)
310 Вызывает _compare_value(s.issuperset(set(["one", "two"])), True)
311 Вызывает _compare_value(s.issuperset(set(["one", "four"])), False)
```

<a id="sym-2108328"></a>

## _test_set_type

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 313 · function

```
_test_set_type()
```

AST · строки 313–317

```
314 Записывает в p значение set(["one", "two"])
315 Записывает в u значение unreal.Set.cast(str, p)
316 Вызывает _test_set_api(p)
317 Вызывает _test_set_api(u)
```

<a id="sym-2108329"></a>

## _test_dict_api

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 319 · function

```
_test_dict_api(d)
```

AST · строки 319–340

```
320 Вызывает _compare_value(len(d), 2)
321 Вызывает _compare_value("one" in d, True)
322 Вызывает _compare_value("two" in d, True)
323 Вызывает _compare_value("three" in d, False)
324 Записывает в d["three"] значение 3
325 Вызывает _compare_value("three" in d, True)
326 Операция — del d["three"]
327 Вызывает _compare_value("three" in d, False)
328 Вызывает _compare_value(d.get("two", 20), 2)
329 Вызывает _compare_value(d.get("three", 30), 30)
330 Вызывает d.setdefault("two", 20)
331 Вызывает d.setdefault("three", 30)
332 Вызывает _compare_value(d["two"], 2)
333 Вызывает _compare_value(d["three"], 30)
334 Вызывает _compare_value(d.pop("two", 20), 2)
335 Вызывает _compare_value(d.get("three", 3), 30)
336 Вызывает _compare_value(d.get("four", 40), 40)
337 Вызывает d.clear()
338 Вызывает _compare_value(len(d), 0)
339 Вызывает d.update({"one":1, "two":2})
340 Вызывает _compare_value(len(d), 2)
```

<a id="sym-2108330"></a>

## _test_map_type

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 342 · function

```
_test_map_type()
```

AST · строки 342–346

```
343 Записывает в p значение {"one":1, "two":2}
344 Записывает в u значение unreal.Map.cast(str, int, p)
345 Вызывает _test_dict_api(p)
346 Вызывает _test_dict_api(u)
```

<a id="sym-2108331"></a>

## _test_field_path_type

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 348 · function

```
_test_field_path_type()
```

AST · строки 348–382

```
350 Записывает в valid_fp значение "/Script/PythonScriptPlugin.PyTestStruct:StringArray"
353 Записывает в invalid_fp значение "This is junk"
356 Если not unreal.PyTestObject().return_field_path().is_valid()
357   Вызывает _log_error("PyTestObject should return a valid FieldPath")
360 Если not unreal.PyTestObject().field_path.is_valid()
361   Вызывает _log_error("PyTestObject field path property should be valid")
363 Записывает в fp значение unreal.FieldPath()
364 Если fp.is_valid()
365   Вызывает _log_error("Uninitialize field path should not be valid")
367 Записывает в fp значение unreal.FieldPath(valid_fp)
368 Если not fp.is_valid()
369   Вызывает _log_error("Failed to initialize from a valid path.")
371 Записывает в fp значение unreal.FieldPath(invalid_fp)
372 Если fp.is_valid()
373   Вызывает _log_error("Invalid field path should not be valid")
375 Записывает в o значение unreal.PyTestObject()
376 Записывает в o.field_path значение unreal.FieldPath(invalid_fp)
377 Если o.field_path.is_valid()
378   Вызывает _log_error("Invalid field path should not be valid")
380 Записывает в fpA значение unreal.FieldPath.cast(valid_fp)
381 Записывает в fpB значение fpA.copy()
382 Вызывает _compare_value(fpA, fpB)
```

<a id="sym-2108332"></a>

## _test_delegate_name_clash

Plugins/Experimental/PythonScriptPlugin/Content/Python/test_wrapper_types.py, строка 384 · function

```
_test_delegate_name_clash()
```

AST · строки 384–400

```
385 Операция — """ 
	Verify that delegates with the same type/name are not mismatched by the implementation and call the right callback 
	is invoked with the right parameter(s).
	"""
389 Записывает в struct_inst_cb значение PyTestDelegateCallableTest()
390 Записывает в vector_inst_cb значение PyTestDelegateCallableTest()
392 Записывает в cb_struct значение unreal.PyTestStructDelegate()
393 Записывает в cb_vector значение unreal.PyTestVectorDelegate()
394 Вызывает cb_struct.on_name_collision_test_delegate.add_callable(struct_inst_cb.on_struct_delegate)
395 Вызывает cb_vector.on_name_collision_test_delegate.add_callable(vector_inst_cb.on_vector_delegate)
397 Вызывает cb_struct.on_name_collision_test_delegate.broadcast(unreal.PyTestStruct(True, 44))
398 Вызывает cb_vector.on_name_collision_test_delegate.broadcast(unreal.Vector2D(88, 99))
399 Вызывает _compare_value(struct_inst_cb.last_struct_arg.int, 44)
400 Вызывает _compare_value(vector_inst_cb.last_vector_arg.x, 88)
```

<a id="sym-2108333"></a>

## log

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 18 · function

```
None log(msg: str)
```

AST · строки 18–18

```
18 Операция — ...
```

<a id="sym-2108334"></a>

## log_error

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 19 · function

```
None log_error(msg: str)
```

AST · строки 19–19

```
19 Операция — ...
```

<a id="sym-2108335"></a>

## log_warning

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 20 · function

```
None log_warning(msg: str)
```

AST · строки 20–20

```
20 Операция — ...
```

<a id="sym-2108336"></a>

## log_flush

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 21 · function

```
None log_flush()
```

AST · строки 21–21

```
21 Операция — ...
```

<a id="sym-2108337"></a>

## generate_class

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 22 · function

```
None generate_class(type: type)
```

AST · строки 22–22

```
22 Операция — ...
```

<a id="sym-2108338"></a>

## generate_struct

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 23 · function

```
None generate_struct(type: type)
```

AST · строки 23–23

```
23 Операция — ...
```

<a id="sym-2108339"></a>

## generate_enum

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 24 · function

```
None generate_enum(type: type)
```

AST · строки 24–24

```
24 Операция — ...
```

<a id="sym-2108340"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 26 · function

```
None __init__(self, *args: Any, **kwargs: Any)
```

AST · строки 26–26

```
26 Операция — ...
```

<a id="sym-2108341"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 28 · function

```
None __init__(self, *args: Any, **kwargs: Any)
```

AST · строки 28–28

```
28 Операция — ...
```

<a id="sym-2108342"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 30 · function

```
None __init__(self, *args: Any, **kwargs: Any)
```

AST · строки 30–30

```
30 Операция — ...
```

<a id="sym-2108343"></a>

## __init__

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 34 · function

```
__init__(self, encoding, log_func, flush_func, name = '<UE Log>')
```

AST · строки 34–38

```
35 Записывает в self.encoding значение encoding
36 Записывает в self.log_func значение log_func
37 Записывает в self.flush_func значение flush_func
38 Записывает в self.name значение name
```

<a id="sym-2108344"></a>

## writable

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 39 · function

```
writable(self)
```

AST · строки 39–40

```
40 Возвращает True
```

<a id="sym-2108345"></a>

## write

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 41 · function

```
write(self, b)
```

AST · строки 41–43

```
42 Вызывает self.log_func(b.decode(self.encoding))
43 Возвращает len(b)
```

<a id="sym-2108346"></a>

## flush

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 44 · function

```
flush(self)
```

AST · строки 44–45

```
45 Вызывает self.flush_func()
```

<a id="sym-2108347"></a>

## detach

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 46 · function

```
detach(self)
```

AST · строки 46–47

```
47 Выбрасывает исключение — raise _io.UnsupportedOperation("Not detachable")
```

<a id="sym-2108348"></a>

## close

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 48 · function

```
close(self)
```

AST · строки 48–49

```
49 Выбрасывает исключение — raise _io.UnsupportedOperation("Not closable")
```

<a id="sym-2108349"></a>

## _redirect_warning

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 61 · function

```
_redirect_warning(message, category, filename, lineno, file=None, line=None)
```

AST · строки 61–62

```
62 Вызывает log_warning(_warnings.formatwarning(message, category, filename, lineno))
```

<a id="sym-2108350"></a>

## uclass

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 82 · function

```
uclass()
```

AST · строки 82–87

```
83 Операция — '''decorator used to define UClass types from Python'''
84 Вложенное определение — def _uclass(type):
87 Возвращает _uclass
```

<a id="sym-2108351"></a>

## uclass::_uclass

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 84 · function

```
uclass::_uclass(type)
```

AST · строки 84–86

```
85 Вызывает generate_class(type)
86 Возвращает type
```

<a id="sym-2108352"></a>

## ustruct

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 89 · function

```
ustruct()
```

AST · строки 89–94

```
90 Операция — '''decorator used to define UStruct types from Python'''
91 Вложенное определение — def _ustruct(type):
94 Возвращает _ustruct
```

<a id="sym-2108353"></a>

## ustruct::_ustruct

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 91 · function

```
ustruct::_ustruct(type)
```

AST · строки 91–93

```
92 Вызывает generate_struct(type)
93 Возвращает type
```

<a id="sym-2108354"></a>

## uenum

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 96 · function

```
uenum()
```

AST · строки 96–101

```
97 Операция — '''decorator used to define UEnum types from Python'''
98 Вложенное определение — def _uenum(type):
101 Возвращает _uenum
```

<a id="sym-2108355"></a>

## uenum::_uenum

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 98 · function

```
uenum::_uenum(type)
```

AST · строки 98–100

```
99 Вызывает generate_enum(type)
100 Возвращает type
```

<a id="sym-2108356"></a>

## uvalue

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 103 · function

```
ValueDef|_T uvalue(val: _T, meta=None)
```

AST · строки 103–105

```
104 Операция — '''function used to define constant values from Python'''
105 Возвращает ValueDef(val, meta)
```

<a id="sym-2108357"></a>

## uproperty

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 107 · function

```
PropertyDef|_T uproperty(type: _T | _Type[_T], meta=None, getter=None, setter=None)
```

AST · строки 107–109

```
108 Операция — '''function used to define UProperty fields from Python'''
109 Возвращает PropertyDef(type, meta, getter, setter)
```

<a id="sym-2108358"></a>

## ufunction

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 111 · function

```
FunctionDef|_Callable ufunction(meta=None, ret=None, params=None, override=None, static=None, pure=None, getter=None, setter=None)
```

AST · строки 111–115

```
112 Операция — '''decorator used to define UFunction fields from Python'''
113 Вложенное определение — def _ufunction(func):
115 Возвращает _ufunction
```

<a id="sym-2108359"></a>

## ufunction::_ufunction

Plugins/Experimental/PythonScriptPlugin/Content/Python/unreal_core.py, строка 113 · function

```
ufunction::_ufunction(func)
```

AST · строки 113–114

```
114 Возвращает FunctionDef(func, meta, ret, params, override, static, pure, getter, setter)
```

<a id="sym-2108360"></a>

## log_all_render_grids_manually

Plugins/Experimental/RenderGrid/Content/Python/RenderGridLogAll.py, строка 17 · function

```
log_all_render_grids_manually()
```

AST · строки 17–23

```
18 Цикл — for grid in unreal.RenderGridDeveloperLibrary.get_all_render_grid_assets()
19   Цикл — for job in grid.get_render_grid_jobs()
20     Вызывает unreal.log_warning("Job \"" + job.get_job_id() + "\"")
21     Записывает в values значение job.get_remote_control_values()
22     Цикл — for fieldId in values.keys()
23       Вызывает unreal.log_warning(" > [" + fieldId.to_string() + "] " + job.get_remote_control_label_from_field_id(fieldId) + " = " + values.get(fieldId))
```

<a id="sym-2108361"></a>

## log_all_render_grids_builtin

Plugins/Experimental/RenderGrid/Content/Python/RenderGridLogAll.py, строка 26 · function

```
log_all_render_grids_builtin()
```

AST · строки 26–28

```
27 Цикл — for grid in unreal.RenderGridDeveloperLibrary.get_all_render_grid_assets()
28   Вызывает unreal.log_warning(grid.to_debug_string())
```

<a id="sym-2108362"></a>

## start_rendering_all_render_grids

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderAll.py, строка 17 · function

```
start_rendering_all_render_grids()
```

AST · строки 17–19

```
18 Цикл — for grid in unreal.RenderGridDeveloperLibrary.get_all_render_grid_assets()
19   Вызывает grid.render()
```

<a id="sym-2108363"></a>

## start_rendering_all_render_grids

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderAllAndShowProgression.py, строка 17 · function

```
start_rendering_all_render_grids()
```

AST · строки 17–19

```
18 Цикл — for grid in unreal.RenderGridDeveloperLibrary.get_all_render_grid_assets()
19   Вызывает grid.render()
```

<a id="sym-2108364"></a>

## on_tick

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderAllAndShowProgression.py, строка 22 · function

```
on_tick(dt: float)
```

AST · строки 22–26

```
23 Записывает в queue значение unreal.RenderGridQueue.get_currently_rendering_queue()
24 Если queue is not None
25   Записывает в remaining_count_after_current значение unreal.RenderGridQueue.get_remaining_rendering_queues_count() - 1
26   Вызывает unreal.log_warning("Progression of current render grid (" + str(remaining_count_after_current) + " grids in queue):  " + str(queue.get_status_percentage()) + "% (" + str(queue.get_jobs_completed_count()) + "/" + str(queue.get_jobs_count()) + ")")
```

<a id="sym-2108365"></a>

## get_given_frame

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderAllSingleFrame.py, строка 17 · function

```
int get_given_frame()
```

AST · строки 17–23

```
18 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
19 Защищённый блок — try
20   Возвращает int(cmd_parameters['Frame'])
21   Обработчик исключения — except
22     Вызывает unreal.log_error("Missing '-Frame=\"0\"' argument")
23     Возвращает 0
```

<a id="sym-2108366"></a>

## start_rendering_all_render_grids

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderAllSingleFrame.py, строка 26 · function

```
start_rendering_all_render_grids()
```

AST · строки 26–29

```
27 Записывает в frame значение get_given_frame()
28 Цикл — for grid in unreal.RenderGridDeveloperLibrary.get_all_render_grid_assets()
29   Вызывает grid.render_single_frame(frame)
```

<a id="sym-2108367"></a>

## get_given_frame_position

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderAllSingleFramePosition.py, строка 18 · function

```
float get_given_frame_position()
```

AST · строки 18–24

```
19 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
20 Защищённый блок — try
21   Возвращает min(1.0, max(0.0, float(cmd_parameters['FramePosition'])))
22   Обработчик исключения — except
23     Вызывает unreal.log_error("Missing '-FramePosition=\"0.0\"' argument")
24     Возвращает 0.0
```

<a id="sym-2108368"></a>

## start_rendering_all_render_grids

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderAllSingleFramePosition.py, строка 27 · function

```
start_rendering_all_render_grids()
```

AST · строки 27–30

```
28 Записывает в frame_position значение get_given_frame_position()
29 Цикл — for grid in unreal.RenderGridDeveloperLibrary.get_all_render_grid_assets()
30   Вызывает grid.render_single_frame_position(frame_position)
```

<a id="sym-2108369"></a>

## get_given_render_grid_path

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGiven.py, строка 17 · function

```
str get_given_render_grid_path()
```

AST · строки 17–23

```
18 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
19 Защищённый блок — try
20   Возвращает cmd_parameters['RenderGrid']
21   Обработчик исключения — except
22     Вызывает unreal.log_error("Missing '-RenderGrid=/Game/Foo/MyRenderGrid' argument")
23     Возвращает ""
```

<a id="sym-2108370"></a>

## start_rendering_given_render_grid

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGiven.py, строка 26 · function

```
start_rendering_given_render_grid()
```

AST · строки 26–33

```
27 Записывает в render_grid_path значение get_given_render_grid_path()
28 Если render_grid_path != ""
29   Записывает в grid значение unreal.RenderGridDeveloperLibrary.get_render_grid_asset(render_grid_path)
30   Если grid is not None
31     Вызывает grid.render()
32   Иначе
33     Вызывает unreal.log_error("Invalid render grid: " + render_grid_path)
```

<a id="sym-2108371"></a>

## get_given_render_grid_path

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenAndOverrideValues.py, строка 18 · function

```
str get_given_render_grid_path()
```

AST · строки 18–24

```
19 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
20 Защищённый блок — try
21   Возвращает cmd_parameters['RenderGrid']
22   Обработчик исключения — except
23     Вызывает unreal.log_error("Missing '-RenderGrid=/Game/Foo/MyRenderGrid' argument")
24     Возвращает ""
```

<a id="sym-2108372"></a>

## get_given_remote_control_properties

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenAndOverrideValues.py, строка 27 · function

```
dict[str,str] get_given_remote_control_properties()
```

AST · строки 27–44

```
28 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
29 Защищённый блок — try
30   Записывает в json_string значение cmd_parameters['RemoteControlProperties']
31   Обработчик исключения — except
32     Вызывает unreal.log_error("Missing '-RemoteControlProperties=\"{}\"' argument")
33     Возвращает {}
34 Защищённый блок — try
35   Записывает в json_string значение json_string.replace("'", '"').replace('\\"', "'").replace("\\'", '\\"')
36   Вызывает unreal.log_warning("Parsing JSON: " + json_string)
37   Записывает в json_object значение json.loads(json_string)
38   Записывает в result значение {}
39   Цикл — for key in json_object.keys()
40     Записывает в result[key] значение json.dumps(json_object[key])
41   Возвращает result
42   Обработчик исключения — except BaseException as e
43     Вызывает unreal.log_error("-RemoteControlProperties argument contained invalid data: " + str(e))
44     Возвращает {}
```

<a id="sym-2108373"></a>

## start_rendering_given_render_grid

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenAndOverrideValues.py, строка 47 · function

```
start_rendering_given_render_grid()
```

AST · строки 47–62

```
48 Записывает в render_grid_path значение get_given_render_grid_path()
49 Если render_grid_path != ""
50   Записывает в grid значение unreal.RenderGridDeveloperLibrary.get_render_grid_asset(render_grid_path)
51   Если grid is not None
52     Записывает в rc_props значение get_given_remote_control_properties()
53     Цикл — for job in grid.get_enabled_render_grid_jobs()
54       Цикл — for key in rc_props.keys()
55         Записывает в field_id значение job.get_remote_control_field_id_from_label(key)
56         Если field_id is not None
57           Вызывает job.set_remote_control_value(field_id, rc_props[key])
58         Иначе
59           Вызывает unreal.log_error("Could not find RemoteControl property with label: \"" + key + "\"")
60     Вызывает grid.render()
61   Иначе
62     Вызывает unreal.log_error("Invalid render grid: " + render_grid_path)
```

<a id="sym-2108374"></a>

## get_given_render_grid_path

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenAndShowProgression.py, строка 17 · function

```
str get_given_render_grid_path()
```

AST · строки 17–23

```
18 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
19 Защищённый блок — try
20   Возвращает cmd_parameters['RenderGrid']
21   Обработчик исключения — except
22     Вызывает unreal.log_error("Missing '-RenderGrid=/Game/Foo/MyRenderGrid' argument")
23     Возвращает ""
```

<a id="sym-2108375"></a>

## start_rendering_given_render_grid

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenAndShowProgression.py, строка 26 · function

```
start_rendering_given_render_grid()
```

AST · строки 26–33

```
27 Записывает в render_grid_path значение get_given_render_grid_path()
28 Если render_grid_path != ""
29   Записывает в grid значение unreal.RenderGridDeveloperLibrary.get_render_grid_asset(render_grid_path)
30   Если grid is not None
31     Вызывает grid.render()
32   Иначе
33     Вызывает unreal.log_error("Invalid render grid: " + render_grid_path)
```

<a id="sym-2108376"></a>

## on_tick

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenAndShowProgression.py, строка 36 · function

```
on_tick(dt: float)
```

AST · строки 36–39

```
37 Записывает в queue значение unreal.RenderGridQueue.get_currently_rendering_queue()
38 Если queue is not None
39   Вызывает unreal.log_warning("Progression of current render grid:  " + str(queue.get_status_percentage()) + "% (" + str(queue.get_jobs_completed_count()) + "/" + str(queue.get_jobs_count()) + ")")
```

<a id="sym-2108377"></a>

## get_given_render_grid_path

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenSingleFrame.py, строка 17 · function

```
str get_given_render_grid_path()
```

AST · строки 17–23

```
18 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
19 Защищённый блок — try
20   Возвращает cmd_parameters['RenderGrid']
21   Обработчик исключения — except
22     Вызывает unreal.log_error("Missing '-RenderGrid=/Game/Foo/MyRenderGrid' argument")
23     Возвращает ""
```

<a id="sym-2108378"></a>

## get_given_frame

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenSingleFrame.py, строка 26 · function

```
int get_given_frame()
```

AST · строки 26–32

```
27 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
28 Защищённый блок — try
29   Возвращает int(cmd_parameters['Frame'])
30   Обработчик исключения — except
31     Вызывает unreal.log_error("Missing '-Frame=\"0\"' argument")
32     Возвращает 0
```

<a id="sym-2108379"></a>

## start_rendering_given_render_grid

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenSingleFrame.py, строка 35 · function

```
start_rendering_given_render_grid()
```

AST · строки 35–43

```
36 Записывает в render_grid_path значение get_given_render_grid_path()
37 Записывает в frame значение get_given_frame()
38 Если render_grid_path != ""
39   Записывает в grid значение unreal.RenderGridDeveloperLibrary.get_render_grid_asset(render_grid_path)
40   Если grid is not None
41     Вызывает grid.render_single_frame(frame)
42   Иначе
43     Вызывает unreal.log_error("Invalid render grid: " + render_grid_path)
```

<a id="sym-2108380"></a>

## get_given_render_grid_path

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenSingleFramePosition.py, строка 18 · function

```
str get_given_render_grid_path()
```

AST · строки 18–24

```
19 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
20 Защищённый блок — try
21   Возвращает cmd_parameters['RenderGrid']
22   Обработчик исключения — except
23     Вызывает unreal.log_error("Missing '-RenderGrid=/Game/Foo/MyRenderGrid' argument")
24     Возвращает ""
```

<a id="sym-2108381"></a>

## get_given_frame_position

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenSingleFramePosition.py, строка 27 · function

```
float get_given_frame_position()
```

AST · строки 27–33

```
28 Записывает в (cmd_tokens, cmd_switches, cmd_parameters) значение unreal.SystemLibrary.parse_command_line(unreal.SystemLibrary.get_command_line())
29 Защищённый блок — try
30   Возвращает min(1.0, max(0.0, float(cmd_parameters['FramePosition'])))
31   Обработчик исключения — except
32     Вызывает unreal.log_error("Missing '-FramePosition=\"0.0\"' argument")
33     Возвращает 0.0
```

<a id="sym-2108382"></a>

## start_rendering_given_render_grid

Plugins/Experimental/RenderGrid/Content/Python/RenderGridRenderGivenSingleFramePosition.py, строка 36 · function

```
start_rendering_given_render_grid()
```

AST · строки 36–44

```
37 Записывает в render_grid_path значение get_given_render_grid_path()
38 Записывает в frame_position значение get_given_frame_position()
39 Если render_grid_path != ""
40   Записывает в grid значение unreal.RenderGridDeveloperLibrary.get_render_grid_asset(render_grid_path)
41   Если grid is not None
42     Вызывает grid.render_single_frame_position(frame_position)
43   Иначе
44     Вызывает unreal.log_error("Invalid render grid: " + render_grid_path)
```

<a id="sym-2108383"></a>

## tool_raising_exceptions

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/__init__.py, строка 11 · function

```
Generator[None,None,None] tool_raising_exceptions()
```

AST · строки 11–43

```
12 Операция — """Context manager to temporarily enable exception raising in tool calls.

    When used, exceptions in tool calls will be raised normally instead of being
    converted to script errors. This is useful for testing and debugging.

    Example:
        with tool_raising_exceptions():
            # Exceptions will be raised here
            some_toolset.some_tool()

    Note: the ufunction decorator wraps all raised exceptions in RuntimeError,
    so tests must do something like this:

        def tool_that_raises_ValueError():
            ...

        with tool_raising_exceptions():
            with self.assertRaisesRegex(RuntimeError, 'ValueError'):
                tool_that_raises_ValueError()

    or
        with tool_raising_exceptions():
            with self.assertRaises(RuntimeError) as context:
                tool_that_raises_ValueError()
            self.assertIn('ValueError: ', str(context.exception))
    """
39 Операция — from .tool_call_impl import ( tool_raising_exceptions as tool_raising_exceptions_func )
42 В контексте — with tool_raising_exceptions_func()
43   Передаёт управление итератору — yield
```

<a id="sym-2108384"></a>

## tool_call

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/__init__.py, строка 46 · function

```
tool_call(func: Callable[..., Any])
```

AST · строки 46–73

```
47 Операция — """Decorator to wrap and declare a toolset method as a tool.

    Used to mark a method as a tool (UFunction) suitable for calling from an AI
    agent.  Tool method params and return types must be annotated.

    Note: Toolsets are just Blueprint Function Libraries, so tool calls must be
    static methods too.

    Note: Python exceptions in the tool method are caught and raised as script
    errors so the toolset registry can treat them as errors from the tool.
    Script error events however are not broadcast outside of the game thread, so
    tools *must* be called from the game thread in order to properly get errors
    detected.

    Args:
        func: Method to mark as a tool.

    Returns:
        The generated UFunction.

    Raises:
        ToolCallMissingAnnotation: if any params or return type are missing
    annotations that would cause the unreal.ufunction decorator to fail.
    """
72 Операция — from .tool_call_impl import tool_call as tool_call_func
73 Возвращает tool_call_func(func)
```

<a id="sym-2108385"></a>

## reload_module

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/__init__.py, строка 76 · function

```
None reload_module(top_module: ModuleType)
```

AST · строки 76–88

```
77 Операция — """Reload a module and all its submodules, managing toolset registration.

    For any toolset classes found in the modules being reloaded that are
    currently registered, they are unregistered before reload and re-registered
    after.

    Args:
        top_module: The top-level module to reload. All submodules are also reloaded.
    """
87 Операция — from ._reload import reload_module as reload_module_func
88 Вызывает reload_module_func(top_module)
```

<a id="sym-2108386"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/callable_runner.py, строка 15 · function

```
__init__(self, loop: AbstractEventLoop, func: Callable[..., ReturnT])
```

AST · строки 15–24

```
16 Операция — """Initialize the runner.

    Args:
        loop: Asyncio loop to execute func on.
        func: Callable or coroutine that should be executed on the asyncio
            loop.
    """
23 Записывает в self._loop значение loop
24 Записывает в self._func значение func
```

<a id="sym-2108387"></a>

## __call__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/callable_runner.py, строка 26 · function

```
ReturnT __call__(self, *args: Any, **kwargs: Any)
```

AST · строки 26–34

```
27 Операция — """Run the associated function on an asyncio loop."""
29 Операция — @wraps(self._func) def _run_func() -> ReturnT: """Run the associated function synchronously.""" return self._func(*args, **kwargs)
34 Возвращает run_sync_on_loop(self._loop, _run_func)
```

<a id="sym-2108388"></a>

## __call__::_run_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/callable_runner.py, строка 30 · function

```
ReturnT __call__::_run_func()
```

AST · строки 30–32

```
31 Операция — """Run the associated function synchronously."""
32 Возвращает self._func(*args, **kwargs)
```

<a id="sym-2108389"></a>

## wrap_functions

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/callable_runner.py, строка 37 · function

```
wrap_functions( cls, loop: AbstractEventLoop, instance: object, functions: Sequence[Callable[..., Any]] )
```

AST · строки 37–55

```
41 Операция — """Wrap functions of an object instance in CallableRunner.

    Args:
        loop: Asyncio loop to run wrapped functions on.
        instance: Instance with functions to wrap.
        functions: Functions on instance to wrap.

    Raises:
        AttributeError: If any functions are not on the instance.
    """
51 Цикл — for function_name in (func.__name__ for func in functions)
52   Вызывает setattr( instance, function_name, cls(loop, getattr(instance, function_name)) )
```

<a id="sym-2108390"></a>

## __call__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 18 · function

```
ReturnT __call__( self, loop: AbstractEventLoop, func: Callable[[], ReturnT], context: Context | 'ContextLoopRunner' | None = None )
```

AST · строки 18–31

```
22 Операция — """Run a callable on an asyncio loop.

    Args:
        loop: Loop to run the coroutine on.
        func: Callable to call.
        context: Context to use when running the callable.

    Returns:
        Result of the callable.
    """
```

<a id="sym-2108391"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 37 · function

```
__init__( self, context: Context, loop: AbstractEventLoop, run_on_loop: RunSyncOnLoopProtocol )
```

AST · строки 37–50

```
41 Операция — """Initialize the instance.

    Args:
        context: Context to use.
        loop: Loop to run callables on.
        run_on_loop: Used to run a callable on an asyncio loop.
    """
48 Записывает в self._context значение context
49 Записывает в self._loop значение loop
50 Записывает в self._run_on_loop значение run_on_loop
```

<a id="sym-2108392"></a>

## run

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 52 · function

```
ReturnT run(self, func: Callable[..., ReturnT], *args, **kwargs)
```

AST · строки 52–65

```
53 Операция — """Run a callable with this context on an asyncio loop.

    Args:
        func: Function to call.
        *args: Positional arguments for func.
        **kwargs: Keyword arguments for func.

    Returns:
        Return value of func.
    """
63 Возвращает self._run_on_loop( self.loop, lambda: func(*args, **kwargs), context=self.context )
```

<a id="sym-2108393"></a>

## context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 68 · function

```
Context context(self)
```

AST · строки 68–70

```
69 Операция — """Underlying context object."""
70 Возвращает self._context
```

<a id="sym-2108394"></a>

## loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 73 · function

```
AbstractEventLoop loop(self)
```

AST · строки 73–75

```
74 Операция — """Loop callables with be run on."""
75 Возвращает self._loop
```

<a id="sym-2108395"></a>

## copy

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 77 · function

```
ContextLoopRunner copy(self)
```

AST · строки 77–79

```
78 Операция — """Shallow copy this instance."""
79 Возвращает ContextLoopRunner(self.context, self.loop, self._run_on_loop)
```

<a id="sym-2108396"></a>

## __contains__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 81 · function

```
bool __contains__(self, item: Any)
```

AST · строки 81–83

```
82 Операция — """Whether the context contains the specified context var."""
83 Возвращает item in self.context
```

<a id="sym-2108397"></a>

## __getitem__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 85 · function

```
Any __getitem__(self, item: Any)
```

AST · строки 85–87

```
86 Операция — """Get the value of the specified context var."""
87 Возвращает self.context[item]
```

<a id="sym-2108398"></a>

## get

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 89 · function

```
Any get(self, item: ContextVar)
```

AST · строки 89–91

```
90 Операция — """Get the value of the specified context var."""
91 Возвращает self.context.get(item)
```

<a id="sym-2108399"></a>

## __iter__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 93 · function

```
Iterator[ContextVar] __iter__(self)
```

AST · строки 93–95

```
94 Операция — """Iterator over the variables stored in the context object."""
95 Возвращает self.context.__iter__()
```

<a id="sym-2108400"></a>

## __len__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 97 · function

```
int __len__(self)
```

AST · строки 97–99

```
98 Операция — """Number of variables set in the context object."""
99 Возвращает len(self.context)
```

<a id="sym-2108401"></a>

## items

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 101 · function

```
ItemsView[ContextVar,Any] items(self)
```

AST · строки 101–103

```
102 Операция — """All variables and their values in the context object."""
103 Возвращает self.context.items()
```

<a id="sym-2108402"></a>

## keys

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 105 · function

```
KeysView[ContextVar] keys(self)
```

AST · строки 105–107

```
106 Операция — """All variables' keys in the context object."""
107 Возвращает self.context.keys()
```

<a id="sym-2108403"></a>

## values

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 109 · function

```
ValuesView[Any] values(self)
```

AST · строки 109–111

```
110 Операция — """All variables' values in the context object."""
111 Возвращает self.context.values()
```

<a id="sym-2108404"></a>

## get_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/context_loop_runner.py, строка 114 · function

```
Context|None get_context( context: Context | 'ContextLoopRunner' | None )
```

AST · строки 114–127

```
117 Операция — """Get the contextvars.Context.

    Args:
        context: Object to query.

    Returns:
        Underlying contextvars.Context if context isn't None.
    """
125 Возвращает ( context.context if isinstance(context, ContextLoopRunner) else context )
```

<a id="sym-2108405"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 31 · function

```
__init__(self, timeout_poller: TimeoutPoller | None = None)
```

AST · строки 31–48

```
32 Операция — """Initialize the event loop manager.

    Args:
        timeout_poller: Optional timeout poller with parameters to use in
            tests.
    """
38 Вызывает super().__init__()
39 Обновляет self._loop операцией : PollableEventLoop | None = с None
40 Записывает в self._tick_subscription_lock значение RLock()
41 Записывает в self._task_notification_lock значение Lock()
42 Записывает в self._task_notification_count значение 0
43 Записывает в self._task_notification значение Event()
44 Записывает в self._timeout_poller значение timeout_poller or TimeoutPoller( self._MAXIMUM_TICK_TIME, poll_retry_delay=self._RETRY_DELAY )
47 Вызывает self._timeout_poller.set_wait(self._wait_for_task_notification)
48 Записывает в self._initializing значение False
```

<a id="sym-2108406"></a>

## loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 51 · function

```
PollableEventLoop loop(self)
```

AST · строки 51–59

```
52 Операция — """Pollable event loop to schedule tasks on the editor's main thread.

    Raises:
        RuntimeError: If the event loop hasn't been created yet.
    """
57 Если not self._loop
58   Выбрасывает исключение — raise RuntimeError('Event loop not created')
59 Возвращает self._loop
```

<a id="sym-2108407"></a>

## _on_scheduled_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 61 · function

```
None _on_scheduled_task(self)
```

AST · строки 61–65

```
62 Операция — """Handle a scheduled task event."""
63 В контексте — with self._tick_subscription_lock
64   Вызывает self._subscribe_to_tick()
65 Вызывает self._add_task_notification()
```

<a id="sym-2108408"></a>

## _add_task_notification

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 67 · function

```
None _add_task_notification(self)
```

AST · строки 67–71

```
68 Операция — """Track a task notification."""
69 В контексте — with self._task_notification_lock
70   Обновляет self._task_notification_count операцией += с 1
71   Вызывает self._task_notification.set()
```

<a id="sym-2108409"></a>

## _reset_task_notification

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 73 · function

```
None _reset_task_notification(self)
```

AST · строки 73–80

```
74 Операция — """Reset the task notification count and clear the event."""
75 В контексте — with self._task_notification_lock
76   Записывает в self._task_notification_count значение 0
77   Если not self._initializing
78     Вызывает self._task_notification.clear()
79   Иначе
80     Записывает в self._initializing значение False
```

<a id="sym-2108410"></a>

## _wait_for_task_notification

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 82 · function

```
None _wait_for_task_notification(self, timeout_in_seconds: float)
```

AST · строки 82–88

```
83 Операция — """Wait for a task notification or until the timeout elapses.

    Args:
        timeout_in_seconds: Maximum time to wait in seconds.
    """
88 Вызывает self._task_notification.wait(timeout=timeout_in_seconds)
```

<a id="sym-2108411"></a>

## _poll

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 90 · function

```
bool _poll(self)
```

AST · строки 90–107

```
91 Операция — """Poll the loop, unsubscribing if no tasks are running or pending.

    Returns:
        True if tasks were scheduled during the last event loop poll,
        False otherwise.
    """
97 Вызывает self._reset_task_notification()
98 Вызывает self.loop.poll()
99 Записывает в task_notification_count значение self._task_notification_count
100 В контексте — with self._tick_subscription_lock
101   Если ( not self.loop.is_running_or_pending() and task_notification_count == 0 )
105     Вызывает self._unsubscribe_from_tick()
106     Выбрасывает исключение — raise _StopPolling()
107 Возвращает task_notification_count > 0
```

<a id="sym-2108412"></a>

## _on_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 109 · function

```
None _on_tick(self, delta_time: float)
```

AST · строки 109–115

```
110 Операция — """Poll the asyncio event loop."""
111 Записывает в _ значение delta_time
112 Защищённый блок — try
113   Вызывает self._timeout_poller.poll(self._poll)
114   Обработчик исключения — except _StopPolling
115     Операция — pass
```

<a id="sym-2108413"></a>

## _on_register

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 117 · function

```
None _on_register(self)
```

AST · строки 117–132

```
118 Операция — """Set the event loop of the current thread.

    Raises:
        RuntimeError: If a different event loop is already set on the
            thread.
    """
124 Записывает в loop значение self._get_or_create_event_loop()
127 Записывает в existing_event_loop значение get_event_loop_or_none()
128 Записывает в existing_event_loop_is_not_this_loop значение existing_event_loop is not loop
129 Если existing_event_loop_is_not_this_loop
130   Если existing_event_loop
131     Вызывает self._close_event_loop(existing_event_loop)
132   Вызывает asyncio.set_event_loop(loop)
```

<a id="sym-2108414"></a>

## _on_unregister

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 134 · function

```
None _on_unregister(self)
```

AST · строки 134–139

```
135 Операция — """Clear the event loop of the current thread."""
136 Записывает в event_loop значение get_event_loop_or_none()
137 Если event_loop and event_loop is self.loop and self._loop
138   Вызывает self._close_event_loop(self._loop)
139   Записывает в self._loop значение None
```

<a id="sym-2108415"></a>

## _close_event_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 142 · function

```
None _close_event_loop( loop: asyncio.AbstractEventLoop | PollableEventLoop)
```

AST · строки 142–172

```
144 Операция — """Try to close and clear specified event loop."""
145 Защищённый блок — try: # Cancel tasks.
147   Операция — assert ( asyncio.current_task(loop=loop) is None ), 'asyncio Loop cannot be closed from a task'
150   Обработчик исключения — except RuntimeError
151     Операция — pass
152 Записывает в tasks значение asyncio.all_tasks(loop=loop)
153 Цикл — for task in tasks
154   Вызывает task.cancel()
156 Записывает в cancellation значение asyncio.gather(*tasks)
158 Если isinstance(loop, PollableEventLoop)
159   Цикл с условием — while loop.is_running_or_pending()
160     Вызывает loop.poll()
161 Иначе
163   Вызывает asyncio.run(asyncio.sleep(0.0))
165 Защищённый блок — try
166   Записывает в _ значение cancellation.exception()
167   Обработчик исключения — except Exception: # pylint: disable=broad-exception-caught
168     Операция — pass
171 Вызывает loop.close()
172 Вызывает asyncio.set_event_loop(None)
```

<a id="sym-2108416"></a>

## _get_or_create_event_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 174 · function

```
PollableEventLoop _get_or_create_event_loop(self)
```

AST · строки 174–188

```
175 Операция — """Create a pollable event loop.

    Returns:
        PollableEventLoop instance tied to this object.
    """
181 Если self._loop is None
183   Вызывает self._add_task_notification()
184   Записывает в self._initializing значение True
185   Записывает в self._loop значение PollableEventLoop( use_polling=True, on_scheduled_task=self._on_scheduled_task )
188 Возвращает self.loop
```

<a id="sym-2108417"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 194 · function

```
__init__(self, timeout_poller: TimeoutPoller | None = None)
```

AST · строки 194–204

```
195 Операция — """Initialize the instance with no event loop manager.

    Args:
        timeout_poller: Optional timeout poller to use in tests.
    """
200 Записывает в self._timeout_poller значение timeout_poller
201 Записывает в self._reference_count значение 0
202 Записывает в self._exit_stack значение ExitStack()
203 Обновляет self._event_loop_manager операцией : _EditorEventLoopManager | None = с None
204 Записывает в self._lock значение Lock()
```

<a id="sym-2108418"></a>

## __enter__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 206 · function

```
'_ReferenceCountedEditorEventLoopManager' __enter__(self)
```

AST · строки 206–214

```
207 Операция — """Create or reference the editor main thread asyncio event loop."""
208 В контексте — with self._lock
209   Если not self._event_loop_manager
210     Записывает в self._event_loop_manager значение self._exit_stack.enter_context( _EditorEventLoopManager(self._timeout_poller) )
213   Обновляет self._reference_count операцией += с 1
214 Возвращает self
```

<a id="sym-2108419"></a>

## __exit__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 216 · function

```
None __exit__( self, exc_type: type[BaseException] | None, exc_value: BaseException | None, traceback: TracebackType | None )
```

AST · строки 216–228

```
221 Операция — """Destroy or dereference the editor main thread asyncio event loop."""
222 Записывает в _ значение (exc_type, exc_value, traceback)
223 В контексте — with self._lock
224   Операция — assert self._reference_count, '__exit__ called without __enter__'
225   Обновляет self._reference_count операцией -= с 1
226   Если not self._reference_count
227     Записывает в self._event_loop_manager значение None
228     Вызывает self._exit_stack.close()
```

<a id="sym-2108420"></a>

## loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 231 · function

```
PollableEventLoop loop(self)
```

AST · строки 231–238

```
232 Операция — """Pollable event loop to schedule tasks on the editor's main thread.

    Raises:
        RuntimeError: If the event loop hasn't been created yet.
    """
237 Операция — assert self._event_loop_manager
238 Возвращает self._event_loop_manager.loop
```

<a id="sym-2108421"></a>

## __enter__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 246 · function

```
'EditorEventLoopManager' __enter__(self)
```

AST · строки 246–249

```
247 Операция — """Create or reference the editor main thread asyncio event loop."""
248 Вызывает self._ref_counted_event_loop_manager.__enter__()
249 Возвращает self
```

<a id="sym-2108422"></a>

## __exit__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 251 · function

```
None __exit__( self, exc_type: type[BaseException] | None, exc_value: BaseException | None, traceback: TracebackType | None )
```

AST · строки 251–260

```
257 Операция — """Destroy or dereference the editor main thread asyncio event loop."""
258 Вызывает self._ref_counted_event_loop_manager.__exit__( exc_type, exc_value, traceback )
```

<a id="sym-2108423"></a>

## loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_event_loop_manager.py, строка 263 · function

```
PollableEventLoop loop(self)
```

AST · строки 263–269

```
264 Операция — """Pollable event loop to schedule tasks on the editor's main thread.

    Raises:
        RuntimeError: If the event loop hasn't been created yet.
    """
269 Возвращает self._ref_counted_event_loop_manager.loop
```

<a id="sym-2108424"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 25 · function

```
__init__(self)
```

AST · строки 25–31

```
26 Операция — """Initialize defaults."""
27 Вызывает self.__dict__.setdefault('get_unreal_module', real_get_unreal_module)
28 Вызывает self.__dict__.setdefault('get_main_thread_ident', lambda: main_thread().ident)
30 Вызывает self.__dict__.setdefault('get_current_thread_ident', lambda: current_thread().ident)
```

<a id="sym-2108425"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 55 · function

```
__init__(self)
```

AST · строки 55–68

```
56 Операция — """Initialize ticker."""
59 Записывает в self.__tick_thread_id значение _thread_local_storage.get_main_thread_ident()
60 Обновляет self.__tick_callback_handle операцией : Any = с None
62 Записывает в self.__tick_lock значение RLock()
68 Записывает в self.___tick_event значение _TickEvent.STOP
```

<a id="sym-2108426"></a>

## __enter__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 70 · function

```
Self __enter__(self)
```

AST · строки 70–77

```
71 Операция — """Create and install a ticker on the main thread.

    Returns:
        This instance.
    """
76 Записывает в self.__tick_event значение _TickEvent.REGISTER
77 Возвращает self
```

<a id="sym-2108427"></a>

## __exit__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 79 · function

```
None __exit__( self, exc_type: type[BaseException] | None, exc_value: BaseException | None, traceback: TracebackType | None )
```

AST · строки 79–86

```
84 Операция — """Remove the ticker from the main thread if it's registered."""
85 Записывает в _ значение (exc_type, exc_value, traceback)
86 Записывает в self.__tick_event значение _TickEvent.UNREGISTER
```

<a id="sym-2108428"></a>

## _on_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 89 · function

```
None _on_tick(self, delta_time: float)
```

AST · строки 89–96

```
90 Операция — """Called on a tick event.

    Subclasses should implement this method to do work on the main thread.

    Args:
        delta_time: Time elapsed, in seconds, since the last tick.
    """
```

<a id="sym-2108429"></a>

## _on_register

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 99 · function

```
None _on_register(self)
```

AST · строки 99–100

```
100 Операция — """Called on the first tick event."""
```

<a id="sym-2108430"></a>

## _on_unregister

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 103 · function

```
None _on_unregister(self)
```

AST · строки 103–104

```
104 Операция — """Called before this class is unregistered from tick events."""
```

<a id="sym-2108431"></a>

## __tick_event

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 107 · function

```
_TickEvent __tick_event(self)
```

AST · строки 107–109

```
108 Операция — """Scheduled tick event."""
109 Возвращает self.___tick_event
```

<a id="sym-2108432"></a>

## __tick_event

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 112 · function

```
None __tick_event(self, value: _TickEvent)
```

AST · строки 112–125

```
113 Операция — """Set the scheduled tick event."""
114 В контексте — with self.__tick_lock
115   Если self.__tick_event != value
116     Записывает в self.___tick_event значение value
117     Операция — match self.__tick_event: case _TickEvent.REGISTER: self._subscribe_to_and_maybe_fire_tick() case ( _TickEvent.POLL | _TickEvent.UNREGISTER | _TickEvent.STOP ): self.tick_if_on_tick_thread()
```

<a id="sym-2108433"></a>

## __tick_handler

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 127 · function

```
bool __tick_handler(self, delta_time: float)
```

AST · строки 127–153

```
128 Операция — """Called when a tick event fires.

    Args:
        delta_time: Time elapsed, in seconds, since the last tick.

    Returns:
        True to continue ticking, False otherwise.
    """
136 Записывает в continue_ticking значение True
137 Присваивание — tick_event: _TickEvent
138 В контексте — with self.__tick_lock
139   Записывает в tick_event значение self.__tick_event
141 Операция — match tick_event: case _TickEvent.POLL: self._on_tick(delta_time) case _TickEvent.REGISTER: self._on_register() self.__tick_event = _TickEvent.POLL case _TickEvent.UNREGISTER: self._on_unregister() self.__tick_event = _TickEvent.STOP case _TickEvent.STOP: self._unsubscribe_from_tick() continue_ticking = False
153 Возвращает continue_ticking
```

<a id="sym-2108434"></a>

## tick_if_on_tick_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 155 · function

```
tick_if_on_tick_thread(self)
```

AST · строки 155–158

```
156 Операция — """Tick if the current thread is the ticker thread."""
157 Если self._on_tick_thread
158   Вызывает self.__tick_handler(0.0)
```

<a id="sym-2108435"></a>

## _on_tick_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 161 · function

```
bool _on_tick_thread(self)
```

AST · строки 161–167

```
162 Операция — """Whether the caller thread is the tick thread."""
163 Возвращает ( # pylint: disable=no-member _thread_local_storage.get_current_thread_ident() == self.__tick_thread_id )
```

<a id="sym-2108436"></a>

## _subscribe_to_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 169 · function

```
bool _subscribe_to_tick(self)
```

AST · строки 169–182

```
170 Операция — """Subscribe to tick events.

    Returns:
        True if subscribed to the tick event, False if already subscribed.
    """
175 В контексте — with self.__tick_lock
176   Если self.__tick_callback_handle is None
177     Записывает в self.__tick_callback_handle значение ( _thread_local_storage.get_unreal_module() .register_ticker_callback(self.__tick_handler) )
181     Возвращает True
182 Возвращает False
```

<a id="sym-2108437"></a>

## _subscribe_to_and_maybe_fire_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 184 · function

```
None _subscribe_to_and_maybe_fire_tick(self)
```

AST · строки 184–187

```
185 Операция — """Subscribe to tick events and fire a tick now if possible."""
186 Вызывает self._subscribe_to_tick()
187 Вызывает self.tick_if_on_tick_thread()
```

<a id="sym-2108438"></a>

## _unsubscribe_from_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/editor_thread_ticker.py, строка 189 · function

```
None _unsubscribe_from_tick(self)
```

AST · строки 189–195

```
190 Операция — """Unsubscribe from tick events."""
191 В контексте — with self.__tick_lock
192   Если self.__tick_callback_handle is not None
193     Записывает в unreal значение _thread_local_storage.get_unreal_module()
194     Вызывает unreal.unregister_ticker_callback(self.__tick_callback_handle)
195     Записывает в self.__tick_callback_handle значение None
```

<a id="sym-2108439"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 34 · function

```
__init__(self)
```

AST · строки 34–39

```
35 Операция — """Initialize tracking data."""
36 Записывает в self._on_scheduled_task_lock значение RLock()
37 Обновляет self._internal_callables операцией : set[Callable[..., None]] = с set()
38 Обновляет self._running_callables операцией : set[Callable[..., None]] = с set()
39 Обновляет self._running_tasks операцией : set[Task[Any]] = с set()
```

<a id="sym-2108440"></a>

## track_internal_callable

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 41 · function

```
None track_internal_callable(self, callback: Callable[..., None])
```

AST · строки 41–48

```
42 Операция — """Track a callable that is executed when the loop is idle.

    Args:
        callback: Callable to track.
    """
47 В контексте — with self._on_scheduled_task_lock
48   Вызывает self._internal_callables.add(callback)
```

<a id="sym-2108441"></a>

## track_running_handles

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 51 · function

```
Generator[None,None,None] track_running_handles( self, ready_handles: Sequence[Handle] )
```

AST · строки 51–71

```
54 Операция — """Track currently running callables and their associated tasks.

    Tracks currently running callables and their associated tasks so they
    can be ignored if they're rescheduled while running an iteration of the
    pollable loop.

    Args:
        ready_handles: Handles to tasks that are ready to execute on the
            next loop iteration.
    """
64 В контексте — with self._on_scheduled_task_lock
65   Вызывает self._clear_running_handles()
66   Вызывает self._track_running_handles(ready_handles)
67 Защищённый блок — try
68   Передаёт управление итератору — yield
69 finally
70   В контексте — with self._on_scheduled_task_lock
71     Вызывает self._clear_running_handles()
```

<a id="sym-2108442"></a>

## should_notify_on_callable

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 73 · function

```
bool should_notify_on_callable( self, callback: Callable[[], None], is_running_or_pending: bool )
```

AST · строки 73–97

```
77 Операция — """Whether scheduling a callable should result in a task notification.

    Args:
        callback: Callable to query.
        is_running_or_pending: Whether the loop has tasks ready to execute
            or any scheduled tasks.

    Returns:
        True to send a notification for the callable, False otherwise.
    """
87 В контексте — with self._on_scheduled_task_lock
88   Если callback in self._internal_callables
89     Возвращает False
90   Если not is_running_or_pending
91     Возвращает True
92   Если callback in self._running_callables
93     Возвращает False
94   Записывает в maybe_task значение self._get_task_from_callback(callback)
95   Если maybe_task and maybe_task in self._running_tasks
96     Возвращает False
97   Возвращает True
```

<a id="sym-2108443"></a>

## _clear_running_handles

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 99 · function

```
None _clear_running_handles(self)
```

AST · строки 99–102

```
100 Операция — """Clear all tracked running callables and their tasks."""
101 Вызывает self._running_callables.clear()
102 Вызывает self._running_tasks.clear()
```

<a id="sym-2108444"></a>

## _track_running_handles

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 104 · function

```
None _track_running_handles(self, ready_handles: Sequence[Handle])
```

AST · строки 104–119

```
105 Операция — """Track currently running callables and their associated tasks.

    Tracks currently running callables and their associated tasks so they
    can be ignored if they're rescheduled while running an iteration of the
    pollable loop.

    Args:
        ready_handles: Handles to tasks that are ready to execute on the
            next loop iteration.
    """
115 Цикл — for handle in ready_handles
116   Вызывает self._track_running_callable( # pylint: disable=protected-access handle._callback # type: ignore[attr-defined] )
```

<a id="sym-2108445"></a>

## _track_running_callable

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 121 · function

```
None _track_running_callable(self, callback: Callable[..., None])
```

AST · строки 121–130

```
122 Операция — """Track a callable.

    Args:
        callback: Callable to track.
    """
127 Вызывает self._running_callables.add(callback)
128 Записывает в maybe_task значение self._get_task_from_callback(callback)
129 Если maybe_task
130   Вызывает self._running_tasks.add(maybe_task)
```

<a id="sym-2108446"></a>

## _get_task_from_callback

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 133 · function

```
Task[Any]|None _get_task_from_callback( callback: Callable[..., Any] )
```

AST · строки 133–150

```
136 Операция — """Get the task associated with a callback, if any.

    Args:
        callback: Callable to query.

    Returns:
        Task if one is associated, None otherwise.
    """
144 Обновляет maybe_task операцией : Task[Any] | None = с None
145 Если ( hasattr(callback, '__self__') and isinstance(callback.__self__, Task) # type: ignore )
149   Записывает в maybe_task значение callback.__self__
150 Возвращает maybe_task
```

<a id="sym-2108447"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 156 · function

```
__init__( self, use_polling: bool = False, on_scheduled_task: Callable[[], None] | None = None)
```

AST · строки 156–193

```
159 Операция — """Initialize an event loop.

    Args:
        use_polling: Whether to configure the event loop as pollable.
            If this is True, all blocking operations raise an exception and
            the loop must be polled using poll() to make progress.
            If this is False, the class prevents polling (via poll) and
            works in the same way as the default event loop.
        on_scheduled_task: Called whenever a task is scheduled.
    """
169 Обновляет self._notify_on_scheduled_task операцией : ( Callable[[Callable[..., Any]], None] ) = с self.__notify_on_scheduled_task
172 Записывает в self._on_scheduled_task значение on_scheduled_task
173 Записывает в self._task_tracker значение _ScheduledTaskTracker()
177 Вызывает super().__init__()
179 Записывает в self._number_of_internal_tasks значение 0
180 Записывает в self._poller_thread_id значение ( self._get_current_thread_id() if use_polling else None)
187 Записывает в running_tasks значение len(self._ready)
188 Записывает в self._notify_on_scheduled_task значение ( self._task_tracker.track_internal_callable )
191 Вызывает self._poll()
192 Записывает в self._number_of_internal_tasks значение len(self._ready) - running_tasks
193 Записывает в self._notify_on_scheduled_task значение self.__notify_on_scheduled_task
```

<a id="sym-2108448"></a>

## call_soon

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 195 · function

```
Handle call_soon( self, callback: Callable[..., None], *args: Any, context: Context | None = None )
```

AST · строки 195–214

```
199 Операция — """Call a callback on the next event loop update.

    Args:
        callback: Callable to run on the loop.
        *args: Arguments for callback.
        context: Context to use.

    Return:
        Handle that can be used to cancel the scheduled execution.
    """
209 Записывает в result значение super().call_soon( # type: ignore callback, *args, context=context )
212 Операция — assert isinstance(result, Handle)
213 Вызывает self._notify_on_scheduled_task(callback)
214 Возвращает result
```

<a id="sym-2108449"></a>

## call_later

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 216 · function

```
TimerHandle call_later( self, delay: float, callback: Callable[..., None], *args: Any, context: Context | None = None )
```

AST · строки 216–236

```
220 Операция — """Call a callback at the specified time.

    Args:
        delay: Delay in seconds until running the callback.
        callback: Callable to run on the loop.
        *args: Arguments for callback.
        context: Context to use.

    Return:
        Handle that can be used to cancel the scheduled execution.
    """
231 Записывает в result значение super().call_later( # type: ignore delay, callback, *args, context=context )
234 Операция — assert isinstance(result, TimerHandle)
235 Вызывает self._notify_on_scheduled_task(callback)
236 Возвращает result
```

<a id="sym-2108450"></a>

## call_at

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 238 · function

```
TimerHandle call_at( self, when: float, callback: Callable[..., None], *args: Any, context: Context | None = None )
```

AST · строки 238–258

```
242 Операция — """Call a callback at the specified time.

    Args:
        when: When to run the callback.
        callback: Callable to run on the loop.
        *args: Arguments for callback.
        context: Context to use.

    Return:
        Handle that can be used to cancel the scheduled execution.
    """
253 Записывает в result значение super().call_at( # type: ignore when, callback, *args, context=context )
256 Операция — assert isinstance(result, TimerHandle)
257 Вызывает self._notify_on_scheduled_task(callback)
258 Возвращает result
```

<a id="sym-2108451"></a>

## call_soon_threadsafe

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 260 · function

```
Handle call_soon_threadsafe( self, callback: Callable[..., None], *args: Any, context: Context | None = None )
```

AST · строки 260–279

```
264 Операция — """Thread safely call a callback on the next event loop update.

    Args:
        callback: Callable to run on the loop.
        *args: Arguments for callback.
        context: Context to use.

    Return:
        Handle that can be used to cancel the scheduled execution.
    """
274 Записывает в result значение super().call_soon_threadsafe( # type: ignore callback, *args, context=context )
277 Операция — assert isinstance(result, Handle)
278 Вызывает self._notify_on_scheduled_task(callback)
279 Возвращает result
```

<a id="sym-2108452"></a>

## run_in_executor

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 281 · function

```
Future[ReturnT] run_in_executor( self, executor: Executor | None, func: Callable[..., ReturnT], *args: Any )
```

AST · строки 281–300

```
285 Операция — """Run a callable in specified executor.

    Args:
        executor: Executor to run func on, or None to use the loop's
            default executor.
        func: Callable to run.
        *args: Arguments for func.

    Returns:
        Future that resolves to the result of func.
    """
296 Записывает в future_result значение super().run_in_executor( # type: ignore executor, func, *args )
299 Вызывает self._notify_on_scheduled_task(func)
300 Возвращает future_result
```

<a id="sym-2108453"></a>

## poller_thread_id

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 303 · function

```
int|None poller_thread_id(self)
```

AST · строки 303–305

```
304 Операция — """Thread ID that the event loop can be polled on, if any."""
305 Возвращает self._poller_thread_id
```

<a id="sym-2108454"></a>

## run_forever

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 307 · function

```
None run_forever(self)
```

AST · строки 307–310

```
308 Операция — """Raise PollableEventLoopError if called from the poller thread."""
309 Вызывает self._assert_not_poller_thread(self.run_forever.__name__)
310 Вызывает super().run_forever()
```

<a id="sym-2108455"></a>

## run_until_complete

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 312 · function

```
Future[ReturnT] run_until_complete( self, future: Future[ReturnT] | Coroutine[Any, Any, ReturnT] )
```

AST · строки 312–317

```
315 Операция — """Raise PollableEventLoopError if called from the poller thread."""
316 Вызывает self._assert_not_poller_thread(self.run_until_complete.__name__)
317 Возвращает super().run_until_complete(future)
```

<a id="sym-2108456"></a>

## poll

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 319 · function

```
None poll(self)
```

AST · строки 319–322

```
320 Операция — """Execute one iteration of the event loop."""
321 Вызывает self._assert_on_poller_thread(self.poll.__name__)
322 Вызывает self._poll()
```

<a id="sym-2108457"></a>

## _poll

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 324 · function

```
None _poll(self)
```

AST · строки 324–329

```
325 Операция — """Unconditionally execute one iteration of the event loop."""
327 В контексте — with self._task_tracker.track_running_handles(self._ready)
328   Вызывает super().call_soon(self.stop)
329   Вызывает super().run_forever()
```

<a id="sym-2108458"></a>

## is_running_or_pending

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 331 · function

```
bool is_running_or_pending(self)
```

AST · строки 331–333

```
332 Операция — """Whether the loop is running or any tasks are pending."""
333 Возвращает self.is_running() or self._tasks_pending
```

<a id="sym-2108459"></a>

## _tasks_pending

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 336 · function

```
bool _tasks_pending(self)
```

AST · строки 336–339

```
337 Операция — """Whether any tasks are pending."""
338 Записывает в has_ready_tasks значение len(self._ready) > self._number_of_internal_tasks
339 Возвращает bool(has_ready_tasks or self._scheduled)
```

<a id="sym-2108460"></a>

## _assert_not_poller_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 341 · function

```
None _assert_not_poller_thread(self, method: str)
```

AST · строки 341–359

```
342 Операция — """Ensure the current thread is not the polling thread.

    Args:
        method: Method name to add to a raised exception.

    Raises:
        PollableEventLoopError: If the current thread is the polling
            thread.
    """
351 Если ( self.poller_thread_id is not None and self._get_current_thread_id() == self.poller_thread_id )
355   Выбрасывает исключение — raise PollableEventLoopError( f'{type(self)}.{method}() was called from the poller thread ' f'(id={self.poller_thread_id}), which must not be blocked.  ' 'Use poll() instead.' )
```

<a id="sym-2108461"></a>

## _assert_on_poller_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 361 · function

```
None _assert_on_poller_thread(self, method: str)
```

AST · строки 361–381

```
362 Операция — """Ensure the event loop has a poller thread and is on the thread.

    Args:
        method: Method name to add to a raised exception.

    Raises:
        PollableEventLoopError: If event loop doesn't have a configured
        poller thread.
    """
371 Если self.poller_thread_id is None
372   Выбрасывает исключение — raise PollableEventLoopError( f'{type(self)}.{method}() was called without a poller thread ' 'specified. This is not supported, use run_forever() or ' 'run_until_complete() instead.' )
377 Если not self._is_poller_thread
378   Выбрасывает исключение — raise PollableEventLoopError( f'{type(self)}.{method}() was called on a different thread to ' 'the configured poller thread.' )
```

<a id="sym-2108462"></a>

## _is_poller_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 384 · function

```
bool _is_poller_thread(self)
```

AST · строки 384–386

```
385 Операция — """Whether the current thread is the poller thread."""
386 Возвращает self.poller_thread_id == self._get_current_thread_id()
```

<a id="sym-2108463"></a>

## __notify_on_scheduled_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 388 · function

```
None __notify_on_scheduled_task(self, callback: Callable[[], None])
```

AST · строки 388–401

```
389 Операция — """Notify the _on_scheduled_task callable.

    Args:
        callback: Callable being scheduled.
    """
394 Обновляет on_scheduled_task операцией : Callable[[], None] | None = с self._on_scheduled_task
395 Если ( on_scheduled_task and self._task_tracker.should_notify_on_callable( callback, self.is_running_or_pending() ) )
401   Вызывает on_scheduled_task()
```

<a id="sym-2108464"></a>

## _get_current_thread_id

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/pollable_event_loop.py, строка 404 · function

```
int _get_current_thread_id()
```

AST · строки 404–412

```
405 Операция — """Get the current thread ID.

    Returns:
        Current thread ID.
    """
410 Записывает в ident значение current_thread().ident
411 Операция — assert isinstance(ident, int)
412 Возвращает ident
```

<a id="sym-2108465"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/preconfigured_loop_runner.py, строка 19 · function

```
__init__(self, loop: AbstractEventLoop)
```

AST · строки 19–21

```
20 Операция — """Initialize with a loop that is already configured and running."""
21 Записывает в self._loop значение loop
```

<a id="sym-2108466"></a>

## __enter__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/preconfigured_loop_runner.py, строка 23 · function

```
Self __enter__(self)
```

AST · строки 23–25

```
24 Операция — """Do nothing as the loop is already configured."""
25 Возвращает self
```

<a id="sym-2108467"></a>

## __exit__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/preconfigured_loop_runner.py, строка 27 · function

```
__exit__( self, exc_type: type[BaseException] | None, exc_val: BaseException | None, exc_tb: TracebackType )
```

AST · строки 27–32

```
32 Операция — """Do nothing as the loop is already configured."""
```

<a id="sym-2108468"></a>

## close

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/preconfigured_loop_runner.py, строка 34 · function

```
None close(self)
```

AST · строки 34–35

```
35 Операция — """Do nothing as the loop is already configured."""
```

<a id="sym-2108469"></a>

## get_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/preconfigured_loop_runner.py, строка 37 · function

```
AbstractEventLoop get_loop(self)
```

AST · строки 37–39

```
38 Операция — """Return the referenced event loop."""
39 Возвращает self._loop
```

<a id="sym-2108470"></a>

## run

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/preconfigured_loop_runner.py, строка 41 · function

```
ReturnT run( self, coro: Coroutine[None, None, ReturnT] | Awaitable[ReturnT], *, context: Context | ContextLoopRunner | None = None )
```

AST · строки 41–57

```
45 Операция — """Run a coroutine or awaitable on this object's loop.

    Args:
        coro: Coroutine or awaitable.
        context: Context to use when running coro.

    Returns:
        Result of coro.

    Raises:
        ValueError if this object's loop is set on the current thread.
    """
57 Возвращает run_async_on_loop(self._loop, coro, context=context).result()
```

<a id="sym-2108471"></a>

## _check_implements_runner_protocol

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/preconfigured_loop_runner.py, строка 60 · function

```
_check_implements_runner_protocol(cls)
```

AST · строки 60–74

```
61 Операция — """Ensure this class implements the asyncio.Runner protocol."""
62 Цикл — for expected_attribute_name in dir(Runner)
63   Если ( expected_attribute_name.startswith('_') and expected_attribute_name not in ('__enter__', '__exit__') )
67     Переходит к следующей итерации — continue
68   Записывает в attribute значение getattr(cls, expected_attribute_name, None)
69   Операция — assert attribute is not None, ( f'{expected_attribute_name} not found in {cls}' )
72   Операция — assert callable(attribute), ( f'{attribute} ({expected_attribute_name}) is not callable' )
```

<a id="sym-2108472"></a>

## run_async_on_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/run_on_loop.py, строка 16 · function

```
Future[ReturnT] run_async_on_loop( loop: AbstractEventLoop, awaitable: Awaitable[ReturnT], context: Context | ContextLoopRunner | None = None )
```

AST · строки 16–79

```
21 Операция — """Run a coroutine or awaitable on the specified loop.

    Args:
        loop: Loop to run the coroutine on.
        awaitable: Awaitable to run.
        context: Context to use when running coro.

    Returns:
        Future that resolves to the result of coro.

    Raises:
        ValueError: If the loop is set on the current thread.
    """
34 Если get_event_loop_or_none() is loop
35   Выбрасывает исключение — raise ValueError( f'Cannot run and wait for {awaitable} on asyncio loop ' f'{loop} as the loop is running on the current thread which cause ' 'deadlock.' )
41 Если iscoroutine(awaitable)
42   Записывает в coro значение awaitable
43 Иначе
44   Вложенное определение — async def _awaitable_wrapper() -> ReturnT:
48   Записывает в coro значение _awaitable_wrapper()
50 Обновляет future операцией : Future[ReturnT] = с Future()
52 Вложенное определение — def _complete_future(task: Task[Any]) -> None:
66 Вложенное определение — def _schedule_task():
75 Записывает в _ значение loop.call_soon_threadsafe( _schedule_task, context=ContextLoopRunner.get_context(context) )
79 Возвращает future
```

<a id="sym-2108473"></a>

## run_async_on_loop::_awaitable_wrapper

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/run_on_loop.py, строка 44 · function

```
ReturnT run_async_on_loop::_awaitable_wrapper()
```

AST · строки 44–46

```
45 Операция — """Wraps an awaitable with a coroutine."""
46 Возвращает await awaitable
```

<a id="sym-2108474"></a>

## run_async_on_loop::_complete_future

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/run_on_loop.py, строка 52 · function

```
None run_async_on_loop::_complete_future(task: Task[Any])
```

AST · строки 52–64

```
53 Операция — """Complete the captured future with the task's result.

    Args:
        task: Task to read the future's result from.
    """
58 Защищённый блок — try
59   Вызывает future.set_result(task.result())
60   Обработчик исключения — except CancelledError
61     Вызывает future.cancel()
63   Обработчик исключения — except Exception as exception
64     Вызывает future.set_exception(exception)
```

<a id="sym-2108475"></a>

## run_async_on_loop::_schedule_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/run_on_loop.py, строка 66 · function

```
run_async_on_loop::_schedule_task()
```

AST · строки 66–71

```
67 Операция — """Schedule the coroutine on the loop."""
68 Обновляет task операцией : Task[ReturnT] = с loop.create_task( coro, context=ContextLoopRunner.get_context(context) )
71 Вызывает task.add_done_callback(_complete_future)
```

<a id="sym-2108476"></a>

## run_sync_on_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/run_on_loop.py, строка 82 · function

```
ReturnT run_sync_on_loop( loop: AbstractEventLoop, func: Callable[[], ReturnT], context: Context | ContextLoopRunner | None = None )
```

AST · строки 82–110

```
87 Операция — """Run a callable on an asyncio loop.

    Args:
        loop: Loop to run the coroutine on.
        func: Callable to call.
        context: Context to use when running the callable.

    Returns:
        Result of the callable.
    """
98 Если get_event_loop_or_none() is loop
99   Возвращает func()
101 Операция — @wraps(func) async def _call_func_async() -> ReturnT: """Async wrapper around func.""" return func()
108 Возвращает run_async_on_loop( loop, _call_func_async(), context=context ).result()
```

<a id="sym-2108477"></a>

## run_sync_on_loop::_call_func_async

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/run_on_loop.py, строка 102 · function

```
ReturnT run_sync_on_loop::_call_func_async()
```

AST · строки 102–104

```
103 Операция — """Async wrapper around func."""
104 Возвращает func()
```

<a id="sym-2108478"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/timeout_poller.py, строка 12 · function

```
__init__( self, timeout: timedelta, poll_interval: timedelta = timedelta(), poll_retry_delay: timedelta = timedelta(), wait: Callable[[float], None] | None = None)
```

AST · строки 12–31

```
17 Операция — """Initialize the poller.

    Args:
        timeout: Maximum time to poll.
        poll_interval: Time to wait between each poll.
        poll_retry_delay: Time to wait before retrying polling once.
            If this is non-zero, poll() will attempt to call the
            pollable one more time after it returns False.
        wait: Used to wait for poll_interval or poll_retry_delay.
    """
27 Записывает в self._perf_counter значение perf_counter
28 Вызывает self.set_wait(wait=wait)
29 Записывает в self._timeout_in_seconds значение timeout.total_seconds()
30 Записывает в self._poll_interval_in_seconds значение poll_interval.total_seconds()
31 Записывает в self._poll_retry_delay_in_seconds значение poll_retry_delay.total_seconds()
```

<a id="sym-2108479"></a>

## set_wait

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/timeout_poller.py, строка 33 · function

```
set_wait(self, wait: Callable[[float], None] | None = None)
```

AST · строки 33–39

```
34 Операция — """Set the wait callable (exposed for tests).

    Args:
        wait: Callable used to wait for poll_interval or poll_retry_delay.
    """
39 Записывает в self._wait значение wait or sleep
```

<a id="sym-2108480"></a>

## timeout

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/timeout_poller.py, строка 42 · function

```
timedelta timeout(self)
```

AST · строки 42–44

```
43 Операция — """Maximum time to poll."""
44 Возвращает timedelta(seconds=self._timeout_in_seconds)
```

<a id="sym-2108481"></a>

## poll_interval

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/timeout_poller.py, строка 47 · function

```
timedelta poll_interval(self)
```

AST · строки 47–49

```
48 Операция — """Poll interval."""
49 Возвращает timedelta(seconds=self._poll_interval_in_seconds)
```

<a id="sym-2108482"></a>

## poll_retry_delay

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/timeout_poller.py, строка 52 · function

```
timedelta poll_retry_delay(self)
```

AST · строки 52–54

```
53 Операция — """Delay before trying to poll again."""
54 Возвращает timedelta(seconds=self._poll_retry_delay_in_seconds)
```

<a id="sym-2108483"></a>

## _create_countdown_timer

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/timeout_poller.py, строка 56 · function

```
Callable[[],float] _create_countdown_timer(self)
```

AST · строки 56–69

```
57 Операция — """Start a countdown timer.

    Returns:
        Callable that returns the remaining time.
    """
62 Записывает в start_timestamp значение self._perf_counter()
63 Возвращает lambda: ( max( self._timeout_in_seconds - (self._perf_counter() - start_timestamp), 0.0 ) )
```

<a id="sym-2108484"></a>

## poll

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/timeout_poller.py, строка 71 · function

```
None poll(self, pollable: Callable[[], bool])
```

AST · строки 71–91

```
72 Операция — """Poll a callable until it returns False or timeout elapses.

    Args:
        pollable: Callable to poll.
    """
77 Записывает в get_remaining_time значение self._create_countdown_timer()
78 Цикл с условием — while True
79   Записывает в continue_polling значение False
81   Цикл — for retry in (bool(self._poll_retry_delay_in_seconds), False)
82     Записывает в continue_polling значение pollable()
83     Если not continue_polling and retry
84       Вызывает self._wait(self._poll_retry_delay_in_seconds)
85       Переходит к следующей итерации — continue
86     Выходит из ближайшего цикла или switch — break
88   Если not continue_polling or get_remaining_time() <= 0.0
89     Выходит из ближайшего цикла или switch — break
91   Вызывает self._wait(self._poll_interval_in_seconds)
```

<a id="sym-2108485"></a>

## get_event_loop_or_none

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_asyncio/utilities.py, строка 7 · function

```
AbstractEventLoop|None get_event_loop_or_none()
```

AST · строки 7–16

```
8 Операция — """Get the asyncio event loop on the current thread.

    Returns:
        Event loop on the current thread or None if no event loop is set.
    """
13 Защищённый блок — try
14   Возвращает get_event_loop()
15   Обработчик исключения — except RuntimeError
16     Возвращает None
```

<a id="sym-2108486"></a>

## is_complete

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 17 · function

```
bool is_complete(self)
```

AST · строки 17–18

```
18 Операция — """Whether the result is complete."""
```

<a id="sym-2108487"></a>

## value

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 21 · function

```
Any value(self)
```

AST · строки 21–22

```
22 Операция — """JSON value of the result when complete."""
```

<a id="sym-2108488"></a>

## error

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 25 · function

```
Any error(self)
```

AST · строки 25–26

```
26 Операция — """Error message if complete and the call failed."""
```

<a id="sym-2108489"></a>

## is_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 36 · function

```
bool is_available(cls)
```

AST · строки 36–37

```
37 Операция — """Whether the registry is available."""
```

<a id="sym-2108490"></a>

## is_toolset_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 40 · function

```
bool is_toolset_registered(cls, toolset_name: str)
```

AST · строки 40–41

```
41 Операция — """Whether a toolset is reigstered."""
```

<a id="sym-2108491"></a>

## is_toolset_class_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 44 · function

```
bool is_toolset_class_registered(cls, toolset_class: type)
```

AST · строки 44–45

```
45 Операция — """Whether a toolset class is registered."""
```

<a id="sym-2108492"></a>

## register_toolset_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 48 · function

```
None register_toolset_class(cls, toolset_class: type)
```

AST · строки 48–49

```
49 Операция — """Register a toolset."""
```

<a id="sym-2108493"></a>

## unregister_toolset_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 52 · function

```
None unregister_toolset_class(cls, toolset_class: type)
```

AST · строки 52–53

```
53 Операция — """Unregister a toolset."""
```

<a id="sym-2108494"></a>

## execute_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 56 · function

```
ToolCallAsyncResultProtocol execute_tool( cls, toolset_name: str, tool_name: str, json_input: str )
```

AST · строки 56–59

```
59 Операция — """Execute a tool."""
```

<a id="sym-2108495"></a>

## get_toolset_registry

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 62 · function

```
ToolsetRegistryProtocol get_toolset_registry()
```

AST · строки 62–68

```
63 Операция — """Get the toolset registry class.

    Returns:
        ToolsetRegistry class.
    """
68 Возвращает get_unreal_module().ToolsetRegistry
```

<a id="sym-2108496"></a>

## find_toolset_classes

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 71 · function

```
list[type] find_toolset_classes(modules_to_search: list[ModuleType])
```

AST · строки 71–91

```
72 Операция — """Find toolset classes in a set of modules.

    Args:
        modules_to_search: Modules to search for toolset classes.

    Returns:
        List toolset classes found in the specified modules.
    """
80 Записывает в unreal значение get_unreal_module()
81 Обновляет toolset_classes операцией : list[type] = с []
82 Цикл — for module in modules_to_search
83   Цикл — for attr_name in dir(module)
84     Записывает в obj значение getattr(module, attr_name, None)
85     Если ( isinstance(obj, type) and issubclass(obj, unreal.ToolsetDefinition) and # type: ignore getattr(obj, '__module__', '') == module.__name__ )
90       Вызывает toolset_classes.append(obj)
91 Возвращает toolset_classes
```

<a id="sym-2108497"></a>

## register_toolset_classes

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 94 · function

```
list[str] register_toolset_classes(toolset_classes: list[type])
```

AST · строки 94–114

```
95 Операция — """Find and register toolset classes.

    Args:
        toolset_classes: Toolset classes to register. If the class is already
            registered it is re-registered.

    Returns:
        List of errors that occurred while registering toolset classes.
    """
104 Записывает в registry значение get_toolset_registry()
105 Обновляет errors операцией : list[str] = с []
106 Если registry.is_available()
107   Цикл — for toolset_class in toolset_classes
108     Если registry.is_toolset_class_registered(toolset_class)
109       Вызывает registry.unregister_toolset_class(toolset_class)
110     Защищённый блок — try
111       Вызывает registry.register_toolset_class(toolset_class)
112       Обработчик исключения — except Exception as e: # pylint: disable=broad-exception-caught
113         Вызывает errors.append(f'Failed to register {toolset_class}: {str(e)}')
114 Возвращает errors
```

<a id="sym-2108498"></a>

## unregister_toolset_classes

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 117 · function

```
list[type] unregister_toolset_classes(toolset_classes: list[type])
```

AST · строки 117–133

```
118 Операция — """Unregister registered toolset classes in modules.

    Args:
        toolset_classes: References toolset classes to unregister.

    Returns:
        List of unregistered toolset classes.
    """
126 Записывает в registry значение get_toolset_registry()
127 Обновляет unregistered_toolset_classes операцией : list[type] = с []
128 Если registry.is_available()
129   Цикл — for toolset_class in toolset_classes
130     Если registry.is_toolset_class_registered(toolset_class)
131       Вызывает registry.unregister_toolset_class(toolset_class)
132       Вызывает unregistered_toolset_classes.append(toolset_class)
133 Возвращает unregistered_toolset_classes
```

<a id="sym-2108499"></a>

## execute_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_registry_interface.py, строка 154 · function

```
Mapping[str,Any] execute_tool( toolset_name: str, tool_name: str, tool_input: Mapping[str, Any] )
```

AST · строки 154–204

```
157 Операция — """Execute a tool via the registry.

    Args:
        toolset_name: The name of the toolset being executed.
        tool_name: The name of the tool to execute.
        tool_input: The request object providing parameters to the tool.

    Raises:
        ToolsetToolInvocationNoOutput: Raised when execute_tool returns a
            unexpected return value.
        ToolsetToolInvocationError: Raised when execute_tool returns an error
            message.
        ToolsetIsNotRegistered: Raised when the executing toolset is not
            registered.

    Returns:
        Mapping: The response data from the tool.
    """
175 Записывает в registry значение get_toolset_registry()
176 Записывает в dumped_input значение json.dumps(tool_input)
177 Записывает в async_result значение registry.execute_tool(toolset_name, tool_name, dumped_input)
182 Если not isinstance(async_result, ToolCallAsyncResultProtocol)
183   Выбрасывает исключение — raise ToolsetToolInvocationNoOutput()
187 Цикл с условием — while not async_result.is_complete: # Yielding to the next event loop update is fine as the editor event # loop is executed for one iteration roughly every 16ms.
190   Операция — await sleep(0.0)
192 Записывает в error значение async_result.error
193 Если error
194   Если registry.is_toolset_registered(toolset_name)
195     Выбрасывает исключение — raise ToolsetToolInvocationError(error)
196   Выбрасывает исключение — raise ToolsetIsNotRegistered(f'{toolset_name} is not registered')
198 Записывает в value значение async_result.value
199 Защищённый блок — try
200   Возвращает json.loads(value)
201   Обработчик исключения — except (TypeError, json.JSONDecodeError) as json_load_error
202     Выбрасывает исключение — raise ToolsetToolInvocationError( f'{toolset_name}.{tool_name} produced invalid JSON output' ) from json_load_error
```

<a id="sym-2108500"></a>

## _find_modules

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_reload.py, строка 16 · function

```
list[ModuleType] _find_modules(top_module: ModuleType)
```

AST · строки 16–34

```
17 Операция — """Find the specified module / package and all modules under it.

    Args:
        top_module: Module to search from.
    """
22 Записывает в package_name значение top_module.__name__
23 Обновляет modules операцией : list[ModuleType] = с []
24 Цикл — for module_name, module in sys.modules.items()
25   Записывает в is_in_or_is_package_module значение ( module_name == package_name or module_name.startswith(f'{package_name}.') )
29   Записывает в loaded_from_a_file значение ( hasattr(module, '__file__') and module.__file__ is not None )
32   Если is_in_or_is_package_module and loaded_from_a_file
33     Вызывает modules.append(module)
34 Возвращает modules
```

<a id="sym-2108501"></a>

## _get_module_or_container_module_name

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_reload.py, строка 37 · function

```
str _get_module_or_container_module_name(obj: Any)
```

AST · строки 37–64

```
38 Операция — """Determine whether an object is a module or get the container module.

    Args:
        obj: Object to query.

    Returns:
        A module name if the object is a module, the container module name
        if object isn't a module and has a __module__ attribute, an empty
        string otherwise.
    """
48 Записывает в unreal значение get_unreal_module()
49 Записывает в module_name значение ''
50 Если isinstance(obj, ModuleType)
51   Записывает в module_name значение obj.__name__
52 Иначе, если isinstance(getattr(obj, '__module__', None), str)
53   Защищённый блок — try: # Make sure the referenced module is loaded. # If a module is loaded manually (i.e outside of the import # mechanism) the module will not be installed in sys.modules.
57     Записывает в imported_module значение sys.modules[obj.__module__]
58     Записывает в module_name значение imported_module.__name__
59     Обработчик исключения — except Exception: # pylint: disable=broad-exception-caught
60       Вызывает unreal.log_error( f'Module {obj.__module__} referenced by {obj} not ' 'found.' )
64 Возвращает module_name
```

<a id="sym-2108502"></a>

## _sort_by_import_order

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_reload.py, строка 67 · function

```
list[ModuleType] _sort_by_import_order(modules: list[ModuleType])
```

AST · строки 67–110

```
68 Операция — """Topologically sort modules by reverse import order.

    Args:
        modules: Module to sort.

    Returns:
        Modules sorted by reverse import order.
    """
76 Обновляет modules_by_name операцией : dict[str, ModuleType] = с { module.__name__: module for module in modules }
79 Обновляет module_graph операцией : dict[str, set[str]] = с { module.__name__: set() for module in modules }
82 Цикл — for module in modules
83   Записывает в referenced_module_names значение module_graph[module.__name__]
84   Цикл — for attr_name in dir(module)
85     Записывает в referenced_module_name значение _get_module_or_container_module_name( getattr(module, attr_name, None) )
88     Если ( referenced_module_name in modules_by_name and referenced_module_name != module.__name__ )
92       Вызывает referenced_module_names.add(referenced_module_name)
94 Обновляет sorted_modules операцией : list[ModuleType] = с []
95 Цикл с условием — while True
96   Записывает в sorter значение TopologicalSorter(module_graph)
97   Защищённый блок — try
98     Записывает в sorted_modules значение [ modules_by_name[module_name] for module_name in sorter.static_order() ]
102     Выходит из ближайшего цикла или switch — break
103     Обработчик исключения — except CycleError as error: # Attempt to break the cycle. # pylint: disable-next=unbalanced-tuple-unpacking
106       Записывает в _, module_cycle значение error.args[:2]
107       Записывает в importer_name значение module_cycle[-1]
108       Записывает в imported_name значение module_cycle[-2]
109       Вызывает module_graph[importer_name].remove(imported_name)
110 Возвращает sorted_modules
```

<a id="sym-2108503"></a>

## _reload_modules

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_reload.py, строка 113 · function

```
list[str] _reload_modules(modules: list[ModuleType])
```

AST · строки 113–132

```
114 Операция — """Reload modules capturing any exceptions.

    Args:
        modules: Modules to reload.

    Returns:
        List of errors that occurred while reloading modules.
    """
122 Обновляет errors операцией : list[str] = с []
123 Записывает в sorted_modules значение _sort_by_import_order(modules)
124 Цикл — for module in sorted_modules
125   Защищённый блок — try
126     Вызывает importlib.reload(module)
130     Обработчик исключения — except Exception as e: # pylint: disable=broad-exception-caught
131       Вызывает errors.append(f'Failed to reload {module}: {str(e)}')
132 Возвращает errors
```

<a id="sym-2108504"></a>

## _get_class_name

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_reload.py, строка 135 · function

```
str _get_class_name(cls: type)
```

AST · строки 135–144

```
136 Операция — """Get the name of a class within its source module.

    Args:
        cls: Class to query.

    Returns:
        Name of the class within a module.
    """
144 Возвращает f'{cls.__module__}.{cls.__name__}'
```

<a id="sym-2108505"></a>

## _find_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_reload.py, строка 147 · function

```
type|None _find_class(name: str)
```

AST · строки 147–161

```
148 Операция — """Find a class.

    Args:
        name: Class name within a module.

    Returns:
        Class within the module or None if it's not found.
    """
156 Записывает в module_name, class_name значение name.rsplit('.', maxsplit=1)
157 Защищённый блок — try
158   Записывает в module значение sys.modules[module_name]
159   Возвращает getattr(module, class_name, None)
160   Обработчик исключения — except KeyError
161     Возвращает None
```

<a id="sym-2108506"></a>

## reload_module

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_reload.py, строка 164 · function

```
None reload_module(top_module: ModuleType)
```

AST · строки 164–201

```
165 Операция — """Reload a module and all its submodules, managing toolset registration.

    For any toolset classes found in the modules being reloaded that are
    currently registered, they are unregistered before reload and re-registered
    after.

    Args:
        top_module: The top-level module to reload. All submodules are also reloaded.
    """
174 Записывает в unreal значение get_unreal_module()
175 Записывает в modules_to_reload значение _find_modules(top_module)
177 Записывает в unregistered_toolset_class_names значение [ _get_class_name(toolset_class) for toolset_class in unregister_toolset_classes( find_toolset_classes(modules_to_reload) ) ]
184 Записывает в errors значение _reload_modules(modules_to_reload)
186 Обновляет toolset_classes_to_reregister операцией : list[type] = с []
187 Цикл — for toolset_class_name in unregistered_toolset_class_names
188   Записывает в toolset_class значение _find_class(toolset_class_name)
189   Если toolset_class is None
190     Вызывает errors.append( f'Cannot register {toolset_class_name} as it is not found' )
193     Переходит к следующей итерации — continue
194   Вызывает toolset_classes_to_reregister.append(toolset_class)
196 Вызывает errors.extend(register_toolset_classes(toolset_classes_to_reregister))
198 Если errors
199   Вызывает unreal.log_error(f'Errors reloading {top_module.__name__}:')
200   Цикл — for error in errors
201     Вызывает unreal.log_error(error)
```

<a id="sym-2108507"></a>

## get_unreal_module

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/_unreal.py, строка 6 · function

```
ModuleType get_unreal_module()
```

AST · строки 6–14

```
7 Операция — """Lazily import the unreal module.

    Returns:
        unreal Module.
    """
13 Операция — import unreal
14 Возвращает unreal
```

<a id="sym-2108508"></a>

## agent_skill

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/agent_skill.py, строка 7 · function

```
agent_skill(cls)
```

AST · строки 7–21

```
8 Операция — """Decorator that registers a Python-defined AgentSkill.

    Applies @unreal.uclass() and populates the CDO from class attributes:
    - description: taken from the class docstring
    - instructions: taken from the instructions class attribute (str)
    """
14 Записывает в doc значение cls.__doc__
15 Записывает в instructions значение getattr(cls, 'instructions', '')
17 Записывает в cls значение unreal.uclass()(cls)
18 Записывает в cdo значение cls.get_default_object()
19 Вызывает cdo.set_editor_property('description', inspect.cleandoc(doc or ''))
20 Вызывает cdo.set_editor_property('instructions', instructions)
21 Возвращает cls
```

<a id="sym-2108509"></a>

## asset_exists

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/helpers.py, строка 12 · function

```
bool asset_exists(path: str)
```

AST · строки 12–15

```
13 Операция — """True if an asset OR a folder exists at path."""
14 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
15 Возвращает eas.does_directory_exist(path) or eas.does_asset_exist(path)
```

<a id="sym-2108510"></a>

## create_asset

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/helpers.py, строка 18 · function

```
unreal.Object create_asset( folder_path: str, asset_name: str, asset_type: unreal.Class, factory: unreal.Factory)
```

AST · строки 18–27

```
21 Операция — """Creates an asset at folder_path/asset_name. Raises if one already exists."""
22 Если asset_exists(f'{folder_path}/{asset_name}')
23   Выбрасывает исключение — raise RuntimeError(f'create_asset: {asset_name} at {folder_path} already exists')
24 Записывает в new_asset значение unreal.AssetToolsHelpers.get_asset_tools().create_asset( asset_name, folder_path, asset_type, factory)
26 Операция — assert new_asset, f'Unable to create asset {asset_name} at {folder_path}'
27 Возвращает new_asset
```

<a id="sym-2108511"></a>

## compile_blueprint

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/helpers.py, строка 30 · function

```
None compile_blueprint(blueprint: unreal.Blueprint, warnings_as_errors: bool = False)
```

AST · строки 30–44

```
31 Операция — """Compiles a Blueprint and raises with collected error messages on failure."""
32 Вызывает unreal.BlueprintEditorLibrary.compile_blueprint(blueprint)
33 Записывает в status значение blueprint.get_editor_property('Status')
34 Если status == unreal.BlueprintStatus.BS_UP_TO_DATE
35   Завершает вызов без значения
36 Если status == unreal.BlueprintStatus.BS_UP_TO_DATE_WITH_WARNINGS and not warnings_as_errors
37   Завершает вызов без значения
38 Записывает в all_graphs значение unreal.BlueprintEditorLibrary.list_graphs(blueprint)
39 Записывает в error_nodes значение []
40 Цикл — for graph in all_graphs
41   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
42   Обновляет error_nodes операцией += с bp_editor.list_nodes_with_errors()
43 Записывает в error_msgs значение [node.get_editor_property('ErrorMsg') for node in error_nodes]
44 Операция — assert False, f'Blueprint {blueprint} failed to compile. Compile Errors: {error_msgs}'
```

<a id="sym-2108512"></a>

## require_editable

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/helpers.py, строка 47 · function

```
None require_editable(obj: unreal.Object)
```

AST · строки 47–76

```
48 Операция — """Raises RuntimeError if obj (or its owning actor) is in a non-editing level instance."""
49 Обновляет actor операцией : unreal.Actor | None = с None
50 Если isinstance(obj, unreal.Actor)
51   Записывает в actor значение obj
52 Иначе, если isinstance(obj, unreal.ActorComponent)
53   Записывает в outer значение obj.get_outer()
54   Если isinstance(outer, unreal.Actor)
55     Записывает в actor значение outer
56 Если not actor
57   Завершает вызов без значения
58 Записывает в actor_level значение actor.get_outer()
59 Записывает в les значение unreal.get_editor_subsystem(unreal.LevelEditorSubsystem)
60 Операция — assert les
61 Если actor_level == les.get_current_level()
62   Завершает вызов без значения
63 Записывает в world значение actor.get_world()
64 Если not world
65   Завершает вызов без значения
66 Записывает в lib значение unreal.InterchangeEditorScriptLibrary
67 Цикл — for li in unreal.GameplayStatics.get_all_actors_of_class( world, unreal.LevelInstance.static_class())
69   Если li.get_loaded_level() != actor_level
70     Переходит к следующей итерации — continue
71   Если actor not in lib.level_instance_get_editable_actors(li)
72     Выбрасывает исключение — raise RuntimeError( f'{actor.get_actor_label()!r} is inside level instance ' f'{li.get_actor_label()!r} which is not in edit mode. ' 'Call edit_level_instance to edit it.')
76   Завершает вызов без значения
```

<a id="sym-2108513"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/registration.py, строка 14 · function

```
__init__(self, toolset_classes: Sequence[unreal.ToolsetDefinition])
```

AST · строки 14–20

```
15 Операция — """Associate toolsets with a registration.

    Args:
        toolset_classes: Toolsets to associated with this registration.
    """
20 Обновляет self._toolset_classes операцией : Sequence[type] = с tuple(toolset_classes)
```

<a id="sym-2108514"></a>

## _registry

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/registration.py, строка 23 · function

```
ToolsetRegistryProtocol _registry(self)
```

AST · строки 23–25

```
24 Операция — """Toolset registry."""
25 Возвращает get_toolset_registry()
```

<a id="sym-2108515"></a>

## register

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/registration.py, строка 27 · function

```
bool register(self)
```

AST · строки 27–34

```
28 Операция — """Register toolsets with the registry."""
29 Если not self._registry.is_available()
30   Возвращает False
32 Цикл — for toolset_class in self._toolset_classes
33   Вызывает self._registry.register_toolset_class(toolset_class)
34 Возвращает True
```

<a id="sym-2108516"></a>

## unregister

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/registration.py, строка 36 · function

```
None unregister(self)
```

AST · строки 36–42

```
37 Операция — """Unregister toolsets from the registry."""
38 Если not self._registry.is_available()
39   Завершает вызов без значения
41 Цикл — for toolset_class in self._toolset_classes
42   Вызывает self._registry.unregister_toolset_class(toolset_class)
```

<a id="sym-2108517"></a>

## run_test_on_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/__init__.py, строка 13 · function

```
Callable[[TestCaseT_co],Any] run_test_on_thread( func: Callable[[TestCaseT_co], Any] )
```

AST · строки 13–41

```
16 Операция — """Wraps a test case function so that it's run on a background thread.

    This is required to ensure the test is run in a context without an
    asyncio event loop.

    Args:
        func: TestCase member function to wrap. If the TestCase implements a
          _setup() function it's treated as a context manager and entered for
          the duration of func().
    """
26 Операция — @wraps(func) def _wrapper(self: unittest.TestCase) -> None: """Wraps func().""" def _run_on_thread() -> None: """Called from a thread.""" with ExitStack() as exit_stack: setup = getattr(self, '_setup', None) if callable(setup): _ = exit_stack.enter_context(setup()) func(self) # type: ignore with ThreadPoolExecutor(max_workers=1) as executor: _ = executor.submit(_run_on_thread).result()
41 Возвращает _wrapper
```

<a id="sym-2108518"></a>

## run_test_on_thread::_wrapper

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/__init__.py, строка 27 · function

```
None run_test_on_thread::_wrapper(self: unittest.TestCase)
```

AST · строки 27–39

```
28 Операция — """Wraps func()."""
30 Вложенное определение — def _run_on_thread() -> None:
38 В контексте — with ThreadPoolExecutor(max_workers=1) as executor
39   Записывает в _ значение executor.submit(_run_on_thread).result()
```

<a id="sym-2108519"></a>

## run_test_on_thread._wrapper::_run_on_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/__init__.py, строка 30 · function

```
None run_test_on_thread._wrapper::_run_on_thread()
```

AST · строки 30–36

```
31 Операция — """Called from a thread."""
32 В контексте — with ExitStack() as exit_stack
33   Записывает в setup значение getattr(self, '_setup', None)
34   Если callable(setup)
35     Записывает в _ значение exit_stack.enter_context(setup())
36   Вызывает func(self)
```

<a id="sym-2108520"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 18 · function

```
__init__(self)
```

AST · строки 18–20

```
19 Операция — """Initialize the value."""
20 Записывает в self.value значение 0
```

<a id="sym-2108521"></a>

## add

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 22 · function

```
int add(self, value: int)
```

AST · строки 22–32

```
23 Операция — """Add the specified value to this object's value.

    Args:
        value: Value to add to this object's value.

    Returns:
        New value of this object.
    """
31 Обновляет self.value операцией += с value
32 Возвращает self.value
```

<a id="sym-2108522"></a>

## subtract

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 34 · function

```
int subtract(self, value: int)
```

AST · строки 34–44

```
35 Операция — """Subtract the specified value from this object's value.

    Args:
        value: Value to subtract from this object's value.

    Returns:
        New value of this object.
    """
43 Обновляет self.value операцией -= с value
44 Возвращает self.value
```

<a id="sym-2108523"></a>

## test_call_on_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 51 · function

```
test_call_on_loop(self)
```

AST · строки 51–66

```
52 Операция — """Test running a function on an asyncio loop."""
53 В контексте — with create_loop() as loop
54   Записывает в call_args значение ('foo', 'bar')
55   Записывает в call_kwargs значение {'bish': 'bosh'}
56   Записывает в expected_result значение 42
58   Записывает в mock_callable значение mock.Mock(return_value=expected_result)
59   Записывает в runner значение CallableRunner(loop, mock_callable)
60   Записывает в result значение run_on_thread_and_wait_for_completion( lambda: runner(*call_args, **call_kwargs), loop )
63   Вызывает mock_callable.assert_called_once_with( *call_args, **call_kwargs )
66   Вызывает self.assertEqual(result, expected_result)
```

<a id="sym-2108524"></a>

## test_wrap_functions

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 69 · function

```
test_wrap_functions(self)
```

AST · строки 69–90

```
70 Операция — """Test wrapping a synchronous method with a callable runner."""
71 В контексте — with create_loop() as loop
72   Записывает в test значение self
74   Вложенное определение — class _AccumulatorChecksAddCalledFromloop(_Accumulator):
81   Записывает в accumulator значение _AccumulatorChecksAddCalledFromloop()
83   Вызывает CallableRunner.wrap_functions( loop, accumulator, (accumulator.add,) )
86   Вызывает self.assertIsInstance(accumulator.add, CallableRunner)
87   Записывает в result значение run_on_thread_and_wait_for_completion( lambda: accumulator.add(4), loop )
90   Вызывает self.assertEqual(result, 4)
```

<a id="sym-2108525"></a>

## add

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 77 · function

```
int add(self, value: int)
```

AST · строки 77–79

```
78 Вызывает test.assertIs(get_event_loop_or_none(), loop)
79 Возвращает super().add(value)
```

<a id="sym-2108526"></a>

## test_wrap_functions_missing_method_raises

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 93 · function

```
test_wrap_functions_missing_method_raises(self)
```

AST · строки 93–100

```
94 Операция — """Test wrapping a missing method raises."""
95 В контексте — with create_loop() as loop
96   Записывает в accumulator значение _Accumulator()
97   В контексте — with self.assertRaises(AttributeError)
98     Вызывает CallableRunner.wrap_functions( loop, accumulator, (lambda: None,) )
```

<a id="sym-2108527"></a>

## test_wrap_functions_does_not_wrap_unspecified_functions

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 103 · function

```
test_wrap_functions_does_not_wrap_unspecified_functions(self)
```

AST · строки 103–127

```
104 Операция — """Ensure function wrapping is not applied to callables that are not specified."""
105 В контексте — with create_loop() as loop
106   Записывает в test значение self
108   Вложенное определение — class _AccumulatorSubtractNotCalledFromEventLoop(_Accumulator):
115   Записывает в accumulator значение _AccumulatorSubtractNotCalledFromEventLoop()
117   Вызывает CallableRunner.wrap_functions( loop, accumulator, (accumulator.add,) )
120   Вызывает self.assertFalse( isinstance(accumulator.subtract, CallableRunner), msg=type(accumulator.subtract) )
124   Записывает в result значение run_on_thread_and_wait_for_completion( lambda: accumulator.subtract(1), loop )
127   Вызывает self.assertEqual(result, -1)
```

<a id="sym-2108528"></a>

## subtract

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_callable_runner.py, строка 111 · function

```
int subtract(self, value: int)
```

AST · строки 111–113

```
112 Вызывает test.assertIsNone(get_event_loop_or_none(), None)
113 Возвращает super().subtract(value)
```

<a id="sym-2108529"></a>

## run_in_new_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 19 · function

```
Callable[[Any],None] run_in_new_context( func: Callable[[Any], None] )
```

AST · строки 19–29

```
22 Операция — """Decorator that runs a function in a new contextvars context."""
23 Операция — @wraps(func) def _wrapper(self: Any) -> None: """Wraps func().""" context = copy_context() context.run(func, self)
29 Возвращает run_test_on_thread(_wrapper)
```

<a id="sym-2108530"></a>

## run_in_new_context::_wrapper

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 24 · function

```
None run_in_new_context::_wrapper(self: Any)
```

AST · строки 24–27

```
25 Операция — """Wraps func()."""
26 Записывает в context значение copy_context()
27 Вызывает context.run(func, self)
```

<a id="sym-2108531"></a>

## setUp

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 36 · function

```
setUp(self)
```

AST · строки 36–41

```
37 Операция — """Setup a mock that is called from run_sync_on_loop."""
38 Записывает в self._run_sync_on_loop_mock значение mock.Mock( spec=self._run_sync_on_loop, side_effect=lambda unused_loop, func, unused_context: func() )
```

<a id="sym-2108532"></a>

## _run_sync_on_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 43 · function

```
ReturnT _run_sync_on_loop( self, loop: AbstractEventLoop, func: Callable[[], ReturnT], context: Context | 'ContextLoopRunner' | None = None )
```

AST · строки 43–48

```
47 Операция — """Call self._run_sync_on_loop_mock with the provided args."""
48 Возвращает self._run_sync_on_loop_mock(loop, func, context)
```

<a id="sym-2108533"></a>

## _create_context_loop_runner

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 50 · function

```
(tuple[Context,PollableEventLoop,ContextLoopRunner]) _create_context_loop_runner(self)
```

AST · строки 50–57

```
53 Операция — """Create a context loop runner."""
54 Записывает в context значение copy_context()
55 Записывает в loop значение PollableEventLoop()
56 Записывает в runner значение ContextLoopRunner(context, loop, self._run_sync_on_loop)
57 Возвращает (context, loop, runner)
```

<a id="sym-2108534"></a>

## test_init

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 60 · function

```
test_init(self)
```

AST · строки 60–64

```
61 Операция — """Test initializing a loop runner."""
62 Записывает в context, loop, runner значение self._create_context_loop_runner()
63 Вызывает self.assertIs(runner.context, context)
64 Вызывает self.assertIs(runner.loop, loop)
```

<a id="sym-2108535"></a>

## test_run

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 67 · function

```
test_run(self)
```

AST · строки 67–80

```
68 Операция — """Test running a callable on a loop with a context."""
69 Записывает в context, loop, runner значение self._create_context_loop_runner()
70 Записывает в call_args значение (1, 2)
71 Записывает в call_kwargs значение {'three': 'four'}
72 Записывает в expected_return_value значение 42
73 Записывает в mock_callable значение mock.Mock(return_value=expected_return_value)
75 Записывает в result значение runner.run(mock_callable, *call_args, **call_kwargs)
76 Вызывает self.assertEqual(result, expected_return_value)
77 Вызывает mock_callable.assert_called_once_with(*call_args, **call_kwargs)
78 Вызывает self._run_sync_on_loop_mock.assert_called_once_with( loop, mock.ANY, context )
```

<a id="sym-2108536"></a>

## test_copy

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 83 · function

```
test_copy(self)
```

AST · строки 83–89

```
84 Операция — """Test copying a loop runner."""
85 Записывает в _, _, runner значение self._create_context_loop_runner()
86 Записывает в copy_of_runner значение runner.copy()
87 Вызывает self.assertIsNot(runner, copy_of_runner)
88 Вызывает self.assertIs(copy_of_runner.context, runner.context)
89 Вызывает self.assertIs(copy_of_runner.loop, runner.loop)
```

<a id="sym-2108537"></a>

## create_context_var

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 92 · function

```
ContextVar[int] create_context_var()
```

AST · строки 92–96

```
93 Операция — """Test a test context variable."""
94 Обновляет test_var операцией : ContextVar[int] = с ContextVar('test_var')
95 Вызывает test_var.set(42)
96 Возвращает test_var
```

<a id="sym-2108538"></a>

## create_runner_and_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 98 · function

```
(tuple[ContextLoopRunner,ContextVar[int]]) create_runner_and_var_out_of_context(self)
```

AST · строки 98–104

```
101 Операция — """Create a runner and test variable outside of the context."""
102 Записывает в _, _, runner значение self._create_context_loop_runner()
103 Записывает в test_var значение self.create_context_var()
104 Возвращает (runner, test_var)
```

<a id="sym-2108539"></a>

## create_runner_and_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 106 · function

```
(tuple[ContextLoopRunner,ContextVar[int]]) create_runner_and_var_in_context(self)
```

AST · строки 106–112

```
109 Операция — """Create a runner and test variable inside the context."""
110 Записывает в test_var значение self.create_context_var()
111 Записывает в _, _, runner значение self._create_context_loop_runner()
112 Возвращает (runner, test_var)
```

<a id="sym-2108540"></a>

## test_contains_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 115 · function

```
test_contains_var_out_of_context(self)
```

AST · строки 115–118

```
116 Операция — """Test contains with a variable out of the context"""
117 Записывает в runner, test_var значение self.create_runner_and_var_out_of_context()
118 Вызывает self.assertNotIn(test_var, runner)
```

<a id="sym-2108541"></a>

## test_contains_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 121 · function

```
test_contains_var_in_context(self)
```

AST · строки 121–124

```
122 Операция — """Test contains with a variable in context"""
123 Записывает в runner, test_var значение self.create_runner_and_var_in_context()
124 Вызывает self.assertIn(test_var, runner)
```

<a id="sym-2108542"></a>

## test_getitem_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 127 · function

```
test_getitem_var_out_of_context(self)
```

AST · строки 127–131

```
128 Операция — """Ensure getitem does not return a variable out of the context"""
129 Записывает в runner, test_var значение self.create_runner_and_var_out_of_context()
130 В контексте — with self.assertRaises(KeyError)
131   Записывает в _ значение runner[test_var]
```

<a id="sym-2108543"></a>

## test_getitem_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 134 · function

```
test_getitem_var_in_context(self)
```

AST · строки 134–137

```
135 Операция — """Ensure getitem returns a variable in context"""
136 Записывает в runner, test_var значение self.create_runner_and_var_in_context()
137 Вызывает self.assertEqual(runner[test_var], test_var.get())
```

<a id="sym-2108544"></a>

## test_get_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 140 · function

```
test_get_var_out_of_context(self)
```

AST · строки 140–143

```
141 Операция — """Ensure get does not return a variable out of the context"""
142 Записывает в runner, test_var значение self.create_runner_and_var_out_of_context()
143 Вызывает self.assertIsNone(runner.get(test_var))
```

<a id="sym-2108545"></a>

## test_get_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 146 · function

```
test_get_var_in_context(self)
```

AST · строки 146–149

```
147 Операция — """Ensure get returns a variable in the context"""
148 Записывает в runner, test_var значение self.create_runner_and_var_in_context()
149 Вызывает self.assertEqual(runner.get(test_var), test_var.get())
```

<a id="sym-2108546"></a>

## test_iter_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 152 · function

```
test_iter_var_out_of_context(self)
```

AST · строки 152–155

```
153 Операция — """Ensure iter returns nothing with a variable out of the context"""
154 Записывает в runner, _ значение self.create_runner_and_var_out_of_context()
155 Вызывает self.assertSequenceEqual(list(runner), [])
```

<a id="sym-2108547"></a>

## test_iter_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 158 · function

```
test_iter_var_in_context(self)
```

AST · строки 158–161

```
159 Операция — """Ensure iter returns a variable in context"""
160 Записывает в runner, test_var значение self.create_runner_and_var_in_context()
161 Вызывает self.assertSequenceEqual(list(runner), [test_var])
```

<a id="sym-2108548"></a>

## test_len_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 164 · function

```
test_len_var_out_of_context(self)
```

AST · строки 164–167

```
165 Операция — """Ensure len returns 0 with a variable out of context."""
166 Записывает в runner, _ значение self.create_runner_and_var_out_of_context()
167 Вызывает self.assertEqual(len(runner), 0)
```

<a id="sym-2108549"></a>

## test_len_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 170 · function

```
test_len_var_in_context(self)
```

AST · строки 170–173

```
171 Операция — """Ensure len returns 1 with a variable in context."""
172 Записывает в runner, _ значение self.create_runner_and_var_in_context()
173 Вызывает self.assertEqual(len(runner), 1)
```

<a id="sym-2108550"></a>

## test_items_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 176 · function

```
test_items_var_out_of_context(self)
```

AST · строки 176–179

```
177 Операция — """Ensure items is empty with a variable out of the context"""
178 Записывает в runner, _ значение self.create_runner_and_var_out_of_context()
179 Вызывает self.assertSequenceEqual(list(runner.items()), [])
```

<a id="sym-2108551"></a>

## test_items_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 182 · function

```
test_items_var_in_context(self)
```

AST · строки 182–187

```
183 Операция — """Test items is with a variable in context"""
184 Записывает в runner, test_var значение self.create_runner_and_var_in_context()
185 Вызывает self.assertSequenceEqual( list(runner.items()), [(test_var, test_var.get())] )
```

<a id="sym-2108552"></a>

## test_keys_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 190 · function

```
test_keys_var_out_of_context(self)
```

AST · строки 190–193

```
191 Операция — """Ensure keys is empty with a variable out of the context"""
192 Записывает в runner, _ значение self.create_runner_and_var_out_of_context()
193 Вызывает self.assertSequenceEqual(list(runner.keys()), [])
```

<a id="sym-2108553"></a>

## test_keys_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 196 · function

```
test_keys_var_in_context(self)
```

AST · строки 196–199

```
197 Операция — """Test keys with a variable in context"""
198 Записывает в runner, test_var значение self.create_runner_and_var_in_context()
199 Вызывает self.assertSequenceEqual(list(runner.keys()), [test_var])
```

<a id="sym-2108554"></a>

## test_values_var_out_of_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 202 · function

```
test_values_var_out_of_context(self)
```

AST · строки 202–205

```
203 Операция — """Ensure values is empty with a variable out of the context"""
204 Записывает в runner, _ значение self.create_runner_and_var_out_of_context()
205 Вызывает self.assertSequenceEqual(list(runner.values()), [])
```

<a id="sym-2108555"></a>

## test_values_var_in_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 208 · function

```
test_values_var_in_context(self)
```

AST · строки 208–211

```
209 Операция — """Test values with a variable in context"""
210 Записывает в runner, test_var значение self.create_runner_and_var_in_context()
211 Вызывает self.assertSequenceEqual(list(runner.values()), [test_var.get()])
```

<a id="sym-2108556"></a>

## test_get_context_with_none

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 214 · function

```
test_get_context_with_none(self)
```

AST · строки 214–216

```
215 Операция — """Ensure get_context() returns None when provided no context."""
216 Вызывает self.assertIsNone(ContextLoopRunner.get_context(None))
```

<a id="sym-2108557"></a>

## test_get_context_with_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 219 · function

```
test_get_context_with_context(self)
```

AST · строки 219–222

```
220 Операция — """Ensure get_context() returns the provided context."""
221 Записывает в context значение copy_context()
222 Вызывает self.assertIs(ContextLoopRunner.get_context(context), context)
```

<a id="sym-2108558"></a>

## test_get_context_with_context_loop_runner

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_context_loop_runner.py, строка 225 · function

```
test_get_context_with_context_loop_runner(self)
```

AST · строки 225–228

```
226 Операция — """Ensure get_context() returns the wrapped context."""
227 Записывает в _, _, runner значение self._create_context_loop_runner()
228 Вызывает self.assertIs(ContextLoopRunner.get_context(runner), runner.context)
```

<a id="sym-2108559"></a>

## _create_ref_counted_editor_event_loop_manager

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 39 · function

```
None _create_ref_counted_editor_event_loop_manager( self, timeout_poller: TimeoutPoller )
```

AST · строки 39–55

```
42 Операция — """Create / recreate the ref counted editor event loop manager.

    Args:
        timeout_poller: Timeout poller to use.
    """
47 Записывает в self._timeout_poller значение ( TimeoutPollerUsingFakePerfCounter.from_timeout_poller( timeout_poller ) )
53 Записывает в self._ref_counted_event_loop_manager значение ( _ReferenceCountedEditorEventLoopManager(self._timeout_poller) )
```

<a id="sym-2108560"></a>

## _setup

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 58 · function

```
Generator[None,None,None] _setup(self)
```

AST · строки 58–77

```
59 Операция — """Set up the test case for a test.

    This is not implemented in setUp() as some tests require the setup to
    be executed on a background thread.
    """
64 В контексте — with ( configure_editor_thread_ticker() as ( fake_unreal_module, get_main_thread_ident, _ ) )
69   Записывает в self._get_main_thread_ident значение get_main_thread_ident
70   Записывает в self._fake_unreal_module значение fake_unreal_module
71   Вызывает self._create_ref_counted_editor_event_loop_manager( # pylint: disable=protected-access _EditorEventLoopManager()._timeout_poller )
75   Передаёт управление итератору — yield
77   Вызывает self._fake_unreal_module.tick()
```

<a id="sym-2108561"></a>

## create_editor_event_loop_manager

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 79 · function

```
EditorEventLoopManager create_editor_event_loop_manager(self)
```

AST · строки 79–88

```
80 Операция — """Create an editor event loop manager for this test.

    Returns:
        EditorEventLoopManager that doesn't reference global state.
    """
85 Записывает в manager значение EditorEventLoopManager()
87 Записывает в manager._ref_counted_event_loop_manager значение self._ref_counted_event_loop_manager
88 Возвращает manager
```

<a id="sym-2108562"></a>

## test_registers_event_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 91 · function

```
test_registers_event_loop(self)
```

AST · строки 91–95

```
92 Операция — """Ensure the manager installs an event loop."""
93 В контексте — with self.create_editor_event_loop_manager() as manager
94   Вызывает self.assertIsInstance(get_event_loop(), PollableEventLoop)
95   Вызывает self.assertIs(get_event_loop(), manager.loop)
```

<a id="sym-2108563"></a>

## test_registers_event_loop_from_non_main_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 98 · function

```
test_registers_event_loop_from_non_main_thread(self)
```

AST · строки 98–111

```
99 Операция — """Ensure the manager installs an event loop from a non-main thread."""
100 Записывает в self._get_main_thread_ident.return_value значение ( self._get_main_thread_ident.return_value + 1 )
103 В контексте — with self.create_editor_event_loop_manager() as manager
104   В контексте — with self.assertRaises(RuntimeError)
105     Вызывает get_event_loop()
106   В контексте — with self.assertRaises(RuntimeError)
107     Записывает в _ значение manager.loop
109   Вызывает self._fake_unreal_module.tick()
110   Вызывает self.assertIsInstance(get_event_loop(), PollableEventLoop)
111   Вызывает self.assertIs(get_event_loop(), manager.loop)
```

<a id="sym-2108564"></a>

## test_unregisters_event_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 114 · function

```
test_unregisters_event_loop(self)
```

AST · строки 114–119

```
115 Операция — """Ensure the manager uninstalls an event loop."""
116 В контексте — with self.create_editor_event_loop_manager() as _
117   Операция — pass
118 В контексте — with self.assertRaises(RuntimeError)
119   Вызывает get_event_loop()
```

<a id="sym-2108565"></a>

## test_can_nest_event_loop_registration

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 122 · function

```
test_can_nest_event_loop_registration(self)
```

AST · строки 122–131

```
123 Операция — """Event loop registration should be reference counted."""
124 В контексте — with self.create_editor_event_loop_manager() as manager
125   В контексте — with manager: # Nesting again shouldn't do anything.
126     В контексте — with self.create_editor_event_loop_manager() as _
127       Вызывает self.assertIsInstance(get_event_loop(), PollableEventLoop)
128   Вызывает self.assertIsInstance(get_event_loop(), PollableEventLoop)
130 В контексте — with self.assertRaises(RuntimeError)
131   Записывает в _ значение get_event_loop()
```

<a id="sym-2108566"></a>

## test_unsubscribes_from_tick_event_on_close

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 134 · function

```
test_unsubscribes_from_tick_event_on_close(self)
```

AST · строки 134–138

```
135 Операция — """Ensure unsubscription from the tick event on close."""
136 В контексте — with self.create_editor_event_loop_manager() as _
137   Операция — pass
138 Вызывает self.assertDictEqual(self._fake_unreal_module.tick_callbacks, {})
```

<a id="sym-2108567"></a>

## test_runs_tasks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 141 · function

```
test_runs_tasks(self)
```

AST · строки 141–153

```
142 Операция — """Ensure the event loop can run tasks."""
143 В контексте — with self.create_editor_event_loop_manager() as manager
144   Обновляет tasks_and_expected_result операцией : list[tuple[Task[Any], int]] = с []
145   Цикл — for result in [42, 24, 12]
146     Записывает в async_mock значение mock.AsyncMock(return_value=result)
147     Вызывает tasks_and_expected_result.append( (manager.loop.create_task(async_mock()), result))
150   Вызывает self._fake_unreal_module.tick()
151   Цикл — for task, expected_result in tasks_and_expected_result
152     Вызывает self.assertTrue(task.done())
153     Вызывает self.assertEqual(task.result(), expected_result)
```

<a id="sym-2108568"></a>

## _schedule_chained_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 156 · function

```
list[Task[Any]] _schedule_chained_task( self, manager: EditorEventLoopManager, main_task_yields: bool = True )
```

AST · строки 156–200

```
160 Операция — """Schedule a task that yields and then creates another task.

    Args:
        manager: Event loop manager to schedule task with.
        main_task_yields: Whether the main task should yield before
            starting the final task.

    Returns:
        List that is updated with scheduled tasks.
    """
170 Обновляет tasks операцией : list[Task[Any]] = с []
172 Записывает в internal_event_loop_manager значение ( manager._ref_counted_event_loop_manager ._event_loop_manager )
176 Операция — assert internal_event_loop_manager
178 Записывает в loop значение manager.loop
180 Вложенное определение — def advance_time():
187 Вложенное определение — async def last():
191 Вложенное определение — async def yield_then_schedule_last():
199 Вызывает tasks.append(loop.create_task(yield_then_schedule_last()))
200 Возвращает tasks
```

<a id="sym-2108569"></a>

## _schedule_chained_task::advance_time

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 180 · function

```
_schedule_chained_task::advance_time()
```

AST · строки 180–185

```
181 Операция — """Advance time a fraction of a tick"""
182 Вызывает self._timeout_poller.fake_perf_counter.advance_time( # pylint: disable=protected-access internal_event_loop_manager._timeout_poller.timeout / 4 )
```

<a id="sym-2108570"></a>

## _schedule_chained_task::last

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 187 · function

```
_schedule_chained_task::last()
```

AST · строки 187–189

```
188 Операция — """Do nothing."""
189 Вызывает advance_time()
```

<a id="sym-2108571"></a>

## _schedule_chained_task::yield_then_schedule_last

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 191 · function

```
_schedule_chained_task::yield_then_schedule_last()
```

AST · строки 191–197

```
192 Операция — """Schedule last() after yielding control."""
193 Если main_task_yields
194   Операция — await sleep(0)
195 Вызывает advance_time()
196 Вызывает tasks.append(loop.create_task(last()))
197 Вызывает advance_time()
```

<a id="sym-2108572"></a>

## test_runs_batches_of_tasks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 203 · function

```
test_runs_batches_of_tasks(self)
```

AST · строки 203–217

```
204 Операция — """Ensure the event loop can run a batch of tasks."""
205 В контексте — with self.create_editor_event_loop_manager() as manager
206   Записывает в tasks значение self._schedule_chained_task( manager, main_task_yields=True )
210   Вызывает self._fake_unreal_module.tick()
212   Вызывает self.assertSequenceEqual( [task.done() for task in tasks], [True] * len(tasks), msg=str(tasks) )
217   Вызывает self.assertEqual(len(tasks), 2, msg=str(tasks))
```

<a id="sym-2108573"></a>

## test_does_not_wait_on_retry

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 220 · function

```
test_does_not_wait_on_retry(self)
```

AST · строки 220–244

```
221 Операция — """Ensure no waiting on retry when new tasks are scheduled."""
222 Записывает в poll_retry_delay значение timedelta(seconds=10)
223 Вызывает self._create_ref_counted_editor_event_loop_manager( TimeoutPoller( timedelta(seconds=30), poll_retry_delay=poll_retry_delay ) )
229 Записывает в start_time значение perf_counter()
230 В контексте — with self.create_editor_event_loop_manager() as manager: # Should not wait on initialization.
232   Записывает в elapsed значение perf_counter() - start_time
233   Вызывает self.assertLess(elapsed, poll_retry_delay.total_seconds())
235   Записывает в start_time значение perf_counter()
236   Записывает в tasks значение self._schedule_chained_task( manager, main_task_yields=False )
239   Вызывает self._fake_unreal_module.tick()
241   Записывает в elapsed значение perf_counter() - start_time
242   Вызывает self.assertLess(elapsed, poll_retry_delay.total_seconds())
244   Вызывает self.assertEqual(len(tasks), 2, msg=str(tasks))
```

<a id="sym-2108574"></a>

## test_stops_tasks_on_close

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 247 · function

```
test_stops_tasks_on_close(self)
```

AST · строки 247–254

```
248 Операция — """Ensure the event loop stops pending tasks on close."""
249 В контексте — with self.create_editor_event_loop_manager() as manager
250   Вложенное определение — async def _delayed_task():
253   Записывает в task значение manager.loop.create_task(_delayed_task())
254 Вызывает self.assertTrue(task.cancelled())
```

<a id="sym-2108575"></a>

## test_stops_tasks_on_close::_delayed_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 250 · function

```
test_stops_tasks_on_close::_delayed_task()
```

AST · строки 250–251

```
251 Операция — await sleep(0.0)
```

<a id="sym-2108576"></a>

## test_unsubscribes_from_tick_event_on_no_tasks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 257 · function

```
test_unsubscribes_from_tick_event_on_no_tasks(self)
```

AST · строки 257–267

```
258 Операция — """Test unsubscription from the tick event on task completion."""
259 В контексте — with self.create_editor_event_loop_manager() as manager
260   Записывает в func значение mock.AsyncMock(return_value=42)
261   Записывает в task значение manager.loop.create_task(func())
262   Вызывает self._fake_unreal_module.tick()
263   Вызывает self.assertTrue(task.done())
267   Вызывает self.assertDictEqual(self._fake_unreal_module.tick_callbacks, {})
```

<a id="sym-2108577"></a>

## test_closes_existing_event_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 270 · function

```
test_closes_existing_event_loop(self)
```

AST · строки 270–285

```
271 Операция — """Ensure creation of an event loop closes an existing event loop.

    An asyncio event loop is installed on the main thread by default so
    this ensures it can be replaced with a pollable loop.
    """
276 Обновляет existing_loop операцией : AbstractEventLoop = с _BaseEventLoop()
277 Вызывает set_event_loop(existing_loop)
278 В контексте — with self.create_editor_event_loop_manager() as manager
279   Записывает в loop значение get_event_loop()
280   Вызывает self.assertIs(loop, manager.loop)
281   Вызывает self.assertIsNot(loop, existing_loop)
282   Вызывает self.assertTrue(existing_loop.is_closed())
284 В контексте — with self.assertRaises(RuntimeError)
285   Записывает в _ значение get_event_loop()
```

<a id="sym-2108578"></a>

## run_unittest

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_event_loop_manager.py, строка 289 · function

```
run_unittest()
```

AST · строки 289–291

```
290 Операция — """Run tests with an asyncio loop set."""
291 Вызывает unittest.main()
```

<a id="sym-2108579"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 21 · function

```
__init__(self)
```

AST · строки 21–25

```
22 Операция — """Initialize the fake."""
23 Записывает в self._tick_lock значение RLock()
24 Обновляет self._tick_callbacks операцией : dict[int, Callable[[float], bool]] = с {}
25 Записывает в self._tick_callback_id значение 0
```

<a id="sym-2108580"></a>

## register_ticker_callback

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 27 · function

```
int register_ticker_callback( self, callback: Callable[[float], bool] )
```

AST · строки 27–42

```
30 Операция — """Register a tick callback.

    Args:
        callback: Callback to call on tick().

    Returns:
        Handle to the callback.
    """
38 В контексте — with self._tick_lock
39   Записывает в tick_callback_id значение self._tick_callback_id
40   Обновляет self._tick_callback_id операцией += с 1
41   Записывает в self._tick_callbacks[tick_callback_id] значение callback
42 Возвращает tick_callback_id
```

<a id="sym-2108581"></a>

## unregister_ticker_callback

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 44 · function

```
None unregister_ticker_callback(self, callback_handle: int)
```

AST · строки 44–51

```
45 Операция — """Unregister a tick callback.

    Args:
        callback_handle: Handle to the callback to unregister
    """
50 В контексте — with self._tick_lock
51   Операция — del self._tick_callbacks[callback_handle]
```

<a id="sym-2108582"></a>

## tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 53 · function

```
None tick(self)
```

AST · строки 53–57

```
54 Операция — """Notify tick callbacks."""
55 Цикл — for handle, callback in self.tick_callbacks.items()
56   Если not callback(self.DELTA_TIME)
57     Вызывает self.unregister_ticker_callback(handle)
```

<a id="sym-2108583"></a>

## tick_until

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 59 · function

```
None tick_until(self, maximum_number_of_ticks: int = 1000)
```

AST · строки 59–72

```
60 Операция — """Tick while callbacks are scheduled or until the specified limit.

    Args:
        maximum_number_of_ticks: Maximum number of ticks to execute.
    """
65 Записывает в number_of_ticks значение 0
66 Цикл с условием — while ( len(self._tick_callbacks) > 0 and number_of_ticks < maximum_number_of_ticks )
70   Вызывает self.tick()
71   Вызывает sleep(0.001)
72   Обновляет number_of_ticks операцией += с 1
```

<a id="sym-2108584"></a>

## tick_callbacks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 75 · function

```
Mapping[int,Callable[[float],bool]] tick_callbacks(self)
```

AST · строки 75–78

```
76 Операция — """Registered tick callbacks."""
77 В контексте — with self._tick_lock
78   Возвращает dict(self._tick_callbacks)
```

<a id="sym-2108585"></a>

## install

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 82 · function

```
Generator['FakeTickableUnrealModule',None,None] install( cls, fake_unreal: 'FakeTickableUnrealModule | None' = None )
```

AST · строки 82–100

```
85 Операция — """Install a fake unreal module.

    Args:
        fake_unreal: Fake unreal module to install or None to create a
            new instance.

    Yields:
        Fake unreal module.
    """
94 Записывает в fake значение fake_unreal or cls()
95 В контексте — with mock.patch.object( # pylint: disable=protected-access editor_thread_ticker._thread_local_storage, 'get_unreal_module', return_value=fake )
100   Передаёт управление итератору — yield fake
```

<a id="sym-2108586"></a>

## configure_editor_thread_ticker

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 104 · function

```
(Generator[tuple[FakeTickableUnrealModule,mock.Mock,mock.Mock],None,None]) configure_editor_thread_ticker( main_thread_ident: int | None = None, fake_unreal_module_class: type[FakeTickableUnrealModule] | None = None )
```

AST · строки 104–162

```
113 Операция — """Configure editor_thread_ticker for testing.

    Args:
        main_thread_ident: ID of the thread to treat as the main thread.
            If this isn't specified the current thread is used.
        fake_unreal_module_class: Unreal module class to install on the current
            thread.

    Yields:
        (fake_unreal, get_main_thread_ident_mock,
         get_current_thread_ident_mock) where fake_unreal is a fake
        unreal module that can be ticked to simulate the slate tick event,
        get_main_thread_ident and get_current_thread_ident are mocks that
        return the main and current thread IDs.
    """
128 Записывает в fake_unreal_module_class значение fake_unreal_module_class or FakeTickableUnrealModule
133 Записывает в get_main_thread_ident_mock значение mock.Mock( return_value=( main_thread_ident if main_thread_ident is not None else current_thread().ident ) )
140 Записывает в get_current_thread_ident_mock значение mock.Mock( return_value=current_thread().ident )
143 В контексте — with ( fake_unreal_module_class.install() as fake_unreal_module, mock.patch.object( # pylint: disable=protected-access editor_thread_ticker._thread_local_storage, 'get_main_thread_ident', side_effect=get_main_thread_ident_mock ), mock.patch.object( # pylint: disable=protected-access editor_thread_ticker._thread_local_storage, 'get_current_thread_ident', side_effect=get_current_thread_ident_mock ) )
158   Передаёт управление итератору — yield ( fake_unreal_module, get_main_thread_ident_mock, get_current_thread_ident_mock )
```

<a id="sym-2108587"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 175 · function

```
__init__(self)
```

AST · строки 175–180

```
176 Операция — """Initialize the tracker."""
177 Вызывает super().__init__()
178 Обновляет self.on_tick_delta_times операцией : list[float] = с []
179 Записывает в self.on_register_count значение 0
180 Записывает в self.on_unregister_count значение 0
```

<a id="sym-2108588"></a>

## _on_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 182 · function

```
None _on_tick(self, delta_time: float)
```

AST · строки 182–188

```
183 Операция — """Log a delta time.

    Args:
        delta_time: Time elapsed, in seconds, since the last tick.
    """
188 Вызывает self.on_tick_delta_times.append(delta_time)
```

<a id="sym-2108589"></a>

## _on_register

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 190 · function

```
None _on_register(self)
```

AST · строки 190–192

```
191 Операция — """Log register event."""
192 Обновляет self.on_register_count операцией += с 1
```

<a id="sym-2108590"></a>

## _on_unregister

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 194 · function

```
None _on_unregister(self)
```

AST · строки 194–196

```
195 Операция — """Log unregister event."""
196 Обновляет self.on_unregister_count операцией += с 1
```

<a id="sym-2108591"></a>

## test_init

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 202 · function

```
test_init(self)
```

AST · строки 202–208

```
203 Операция — """Test initialization."""
204 В контексте — with configure_editor_thread_ticker() as _
205   Записывает в tracker значение _EditorThreadTickTracker()
206   Вызывает self.assertSequenceEqual(tracker.on_tick_delta_times, [])
207   Вызывает self.assertEqual(tracker.on_register_count, 0)
208   Вызывает self.assertEqual(tracker.on_unregister_count, 0)
```

<a id="sym-2108592"></a>

## test_on_tick_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 210 · function

```
test_on_tick_thread(self)
```

AST · строки 210–225

```
211 Операция — """Test _on_tick_thread."""
212 В контексте — with ( configure_editor_thread_ticker() as ( _, get_main_thread_ident_mock, get_current_thread_ident_mock ) )
217   В контексте — with _EditorThreadTickTracker() as tracker: # pylint: disable=protected-access
219     Вызывает self.assertTrue(tracker._on_tick_thread)
222     Записывает в get_current_thread_ident_mock.return_value значение ( get_main_thread_ident_mock.return_value + 1 )
225     Вызывает self.assertFalse(tracker._on_tick_thread)
```

<a id="sym-2108593"></a>

## test_register_and_unregister

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 227 · function

```
test_register_and_unregister(self)
```

AST · строки 227–244

```
228 Операция — """Test registration on context enter / exit."""
229 В контексте — with configure_editor_thread_ticker() as (fake_unreal, _, _)
230   Записывает в tracker значение _EditorThreadTickTracker()
231   В контексте — with tracker
232     Вызывает self.assertEqual(tracker.on_register_count, 1)
234     Вызывает self.assertSequenceEqual(tracker.on_tick_delta_times, [0.0])
235     Вызывает self.assertEqual(tracker.on_unregister_count, 0)
236     Вызывает self.assertNotEqual( list(fake_unreal.tick_callbacks.keys()), [] )
239   Вызывает self.assertEqual(tracker.on_register_count, 1)
240   Вызывает self.assertSequenceEqual(tracker.on_tick_delta_times, [0.0])
241   Вызывает self.assertEqual(tracker.on_unregister_count, 1)
242   Вызывает self.assertEqual( list(fake_unreal.tick_callbacks.keys()), [] )
```

<a id="sym-2108594"></a>

## test_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 246 · function

```
test_tick(self)
```

AST · строки 246–272

```
247 Операция — """Ensure tick events are handled by the ticker."""
248 В контексте — with configure_editor_thread_ticker() as (fake_unreal, _, _)
249   Записывает в tracker значение _EditorThreadTickTracker()
250   Вызывает fake_unreal.tick()
251   Вызывает self.assertSequenceEqual(tracker.on_tick_delta_times, [])
253   В контексте — with tracker
254     Записывает в expected_ticks значение [0.0]
255     Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
259     Вызывает fake_unreal.tick()
260     Вызывает expected_ticks.append(FakeTickableUnrealModule.DELTA_TIME)
261     Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
265     Вызывает fake_unreal.tick()
266     Вызывает expected_ticks.append(FakeTickableUnrealModule.DELTA_TIME)
267     Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
270   Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
```

<a id="sym-2108595"></a>

## test_tick_if_on_tick_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 274 · function

```
test_tick_if_on_tick_thread(self)
```

AST · строки 274–295

```
275 Операция — """Test forcing a tick."""
276 В контексте — with ( configure_editor_thread_ticker() as ( _, get_main_thread_ident_mock, get_current_thread_ident_mock ) )
281   В контексте — with _EditorThreadTickTracker() as tracker
282     Записывает в expected_ticks значение [0.0]
283     Вызывает self.assertSequenceEqual(tracker.on_tick_delta_times, expected_ticks)
285     Вызывает tracker.tick_if_on_tick_thread()
286     Вызывает expected_ticks.append(0.0)
287     Вызывает self.assertSequenceEqual(tracker.on_tick_delta_times, expected_ticks)
290     Записывает в get_current_thread_ident_mock.return_value значение ( get_main_thread_ident_mock.return_value + 1 )
294     Вызывает tracker.tick_if_on_tick_thread()
295     Вызывает self.assertSequenceEqual(tracker.on_tick_delta_times, expected_ticks)
```

<a id="sym-2108596"></a>

## test_lifecycle_from_another_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_editor_thread_ticker.py, строка 297 · function

```
test_lifecycle_from_another_thread(self)
```

AST · строки 297–349

```
298 Операция — """Test registration / tick and unregistration from another thread."""
299 Записывает в current_thread_id значение current_thread().ident or 0
300 Записывает в fake_main_thread_id значение current_thread_id + 1
301 В контексте — with configure_editor_thread_ticker( main_thread_ident=fake_main_thread_id ) as (fake_unreal, _, get_current_thread_ident)
304   Записывает в tracker значение _EditorThreadTickTracker()
305   Обновляет expected_ticks операцией : list[float] = с []
306   Вызывает self.assertEqual(tracker.on_register_count, 0)
307   Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
310   Вызывает self.assertEqual(tracker.on_unregister_count, 0)
312   В контексте — with tracker
313     Вызывает self.assertEqual(tracker.on_register_count, 0)
314     Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
319     Записывает в get_current_thread_ident.return_value значение fake_main_thread_id
320     Вызывает fake_unreal.tick()
321     Вызывает self.assertEqual(tracker.on_register_count, 1)
323     Вызывает expected_ticks.append(0.0)
324     Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
328     Вызывает fake_unreal.tick()
329     Вызывает self.assertEqual(tracker.on_register_count, 1)
330     Вызывает expected_ticks.append(FakeTickableUnrealModule.DELTA_TIME)
331     Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
336     Записывает в get_current_thread_ident.return_value значение current_thread_id
338   Вызывает self.assertEqual(tracker.on_unregister_count, 0)
340   Записывает в get_current_thread_ident.return_value значение fake_main_thread_id
341   Вызывает fake_unreal.tick()
342   Вызывает self.assertEqual(tracker.on_unregister_count, 1)
343   Вызывает self.assertEqual(tracker.on_register_count, 1)
344   Вызывает self.assertSequenceEqual( tracker.on_tick_delta_times, expected_ticks )
347   Вызывает self.assertEqual( list(fake_unreal.tick_callbacks.keys()), [] )
```

<a id="sym-2108597"></a>

## _pollable_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 25 · function

```
Generator[PollableEventLoop,None,None] _pollable_loop( on_scheduled_task: Callable[[], None] | None = None )
```

AST · строки 25–32

```
28 Операция — """Context manager yielding a PollableEventLoop configured for polling."""
29 В контексте — with closing(PollableEventLoop( use_polling=True, on_scheduled_task=on_scheduled_task )) as loop
32   Передаёт управление итератору — yield loop
```

<a id="sym-2108598"></a>

## test_poll_makes_forward_progress

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 35 · function

```
None test_poll_makes_forward_progress(self)
```

AST · строки 35–57

```
36 Операция — """poll() must advance the task by exactly one step per call."""
37 Обновляет steps операцией : list[int] = с []
39 Вложенное определение — async def multi_step() -> None:
46 В контексте — with self._pollable_loop() as loop
47   Записывает в task значение loop.create_task(multi_step())
49   Вызывает loop.poll()
50   Вызывает self.assertEqual(steps, [1])
52   Вызывает loop.poll()
53   Вызывает self.assertEqual(steps, [1, 2])
55   Вызывает loop.poll()
56   Вызывает self.assertEqual(steps, [1, 2, 3])
57   Вызывает self.assertTrue(task.done())
```

<a id="sym-2108599"></a>

## test_poll_makes_forward_progress::multi_step

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 39 · function

```
None test_poll_makes_forward_progress::multi_step()
```

AST · строки 39–44

```
40 Вызывает steps.append(1)
41 Операция — await asyncio_sleep(0)
42 Вызывает steps.append(2)
43 Операция — await asyncio_sleep(0)
44 Вызывает steps.append(3)
```

<a id="sym-2108600"></a>

## test_pollable_thread_id

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 60 · function

```
test_pollable_thread_id(self)
```

AST · строки 60–63

```
61 Операция — """pollable_thread_id is the creator thread"""
62 В контексте — with self._pollable_loop() as loop
63   Вызывает self.assertEqual(loop.poller_thread_id, current_thread().ident)
```

<a id="sym-2108601"></a>

## test_is_running_or_pending_with_immediate_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 66 · function

```
test_is_running_or_pending_with_immediate_task(self)
```

AST · строки 66–78

```
67 Операция — """Test is_running_or_pending() with an immediately executed task."""
68 В контексте — with ( self._pollable_loop() as loop, self._create_callback_and_args() as (callback, callback_args) )
72   Вызывает self.assertFalse(loop.is_running_or_pending())
74   Записывает в _ значение loop.call_soon(callback, *callback_args)
75   Вызывает self.assertTrue(loop.is_running_or_pending())
77   Вызывает loop.poll()
78   Вызывает self.assertFalse(loop.is_running_or_pending())
```

<a id="sym-2108602"></a>

## test_is_running_or_pending_with_delayed_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 81 · function

```
test_is_running_or_pending_with_delayed_task(self)
```

AST · строки 81–94

```
82 Операция — """Test is_running_or_pending() with a delayed task."""
83 В контексте — with self._pollable_loop() as loop
84   Вызывает self.assertFalse(loop.is_running_or_pending())
86   Записывает в future значение loop.create_future()
87   Записывает в delay значение 0.1
88   Записывает в _ значение loop.call_later(delay, lambda: future.set_result(None))
89   Вызывает self.assertTrue(loop.is_running_or_pending())
91   Цикл с условием — while not future.done()
92     Вызывает loop.poll()
93     Вызывает time_sleep(delay)
94   Вызывает self.assertFalse(loop.is_running_or_pending())
```

<a id="sym-2108603"></a>

## test_pollable_run_forever_raises

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 97 · function

```
None test_pollable_run_forever_raises(self)
```

AST · строки 97–101

```
98 Операция — """run_forever() must raise from the poller thread."""
99 В контексте — with self._pollable_loop() as loop
100   В контексте — with self.assertRaises(PollableEventLoopError)
101     Вызывает loop.run_forever()
```

<a id="sym-2108604"></a>

## test_pollable_run_until_complete_raises

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 104 · function

```
None test_pollable_run_until_complete_raises(self)
```

AST · строки 104–113

```
105 Операция — """run_until_complete() must raise from the poller thread."""
106 Вложенное определение — async def noop() -> None:
109 В контексте — with self._pollable_loop() as loop
110   Записывает в coro значение noop()
111   В контексте — with self.assertRaises(PollableEventLoopError)
112     Вызывает loop.run_until_complete(coro)
113   Вызывает coro.close()
```

<a id="sym-2108605"></a>

## test_pollable_run_until_complete_raises::noop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 106 · function

```
None test_pollable_run_until_complete_raises::noop()
```

AST · строки 106–107

```
107 Операция — pass
```

<a id="sym-2108606"></a>

## _pollable_notifying_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 117 · function

```
(Generator[tuple[PollableEventLoop,mock.Mock],None,None]) _pollable_notifying_loop(cls)
```

AST · строки 117–124

```
120 Операция — """Yields a loop and task notification handler."""
121 Записывает в notification_handler значение mock.Mock()
122 В контексте — with cls._pollable_loop(on_scheduled_task=notification_handler) as ( loop)
124   Передаёт управление итератору — yield (loop, notification_handler)
```

<a id="sym-2108607"></a>

## _create_callback_and_args

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 128 · function

```
(Generator[tuple[mock.Mock,tuple[int,int]],None,None]) _create_callback_and_args()
```

AST · строки 128–136

```
131 Операция — """Callback and arguments that must be called before generator exit."""
132 Записывает в callback, callback_args значение (mock.Mock(), (42, 24))
133 Защищённый блок — try
134   Передаёт управление итератору — yield (callback, callback_args)
135 finally
136   Вызывает callback.assert_called_once_with(*callback_args)
```

<a id="sym-2108608"></a>

## test_notification_with_no_tasks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 139 · function

```
None test_notification_with_no_tasks(self)
```

AST · строки 139–151

```
140 Операция — """Test task notifications with no tasks."""
141 В контексте — with self._pollable_notifying_loop() as (loop, notification_handler)
142   Вызывает notification_handler.assert_not_called()
144   Вызывает loop.poll()
145   Вызывает notification_handler.assert_not_called()
150   Вызывает loop.poll()
151   Вызывает notification_handler.assert_not_called()
```

<a id="sym-2108609"></a>

## test_notification_on_new_tasks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 154 · function

```
None test_notification_on_new_tasks(self)
```

AST · строки 154–198

```
155 Операция — """Ensure task notifications only fire for new tasks."""
156 В контексте — with self._pollable_notifying_loop() as (loop, notification_handler)
157   Обновляет steps операцией : list[int] = с []
159   Вложенное определение — async def sub_task() -> None:
164   Вложенное определение — async def multi_step_task() -> None:
172   Записывает в task значение loop.create_task(multi_step_task())
173   Вызывает notification_handler.assert_called_once_with()
176   Вызывает notification_handler.reset_mock()
177   Вызывает loop.poll()
178   Вызывает self.assertSequenceEqual(steps, [0])
179   Вызывает notification_handler.assert_not_called()
182   Вызывает notification_handler.reset_mock()
183   Вызывает loop.poll()
184   Вызывает self.assertSequenceEqual(steps, [0, 1])
185   Вызывает notification_handler.assert_not_called()
188   Вызывает notification_handler.reset_mock()
189   Вызывает loop.poll()
190   Вызывает self.assertSequenceEqual(steps, [0, 1, 2])
191   Вызывает self.assertFalse(task.done())
192   Вызывает notification_handler.assert_called_once_with()
194   Цикл с условием — while not task.done()
195     Вызывает loop.poll()
196     Вызывает time_sleep(0.01)
198   Вызывает self.assertSequenceEqual(steps, [0, 1, 2, 3, 4])
```

<a id="sym-2108610"></a>

## test_notification_on_new_tasks::sub_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 159 · function

```
None test_notification_on_new_tasks::sub_task()
```

AST · строки 159–162

```
160 Вызывает steps.append(3)
161 Операция — await asyncio_sleep(0)
162 Вызывает steps.append(4)
```

<a id="sym-2108611"></a>

## test_notification_on_new_tasks::multi_step_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 164 · function

```
None test_notification_on_new_tasks::multi_step_task()
```

AST · строки 164–170

```
165 Вызывает steps.append(0)
166 Операция — await asyncio_sleep(0)
167 Вызывает steps.append(1)
168 Операция — await asyncio_sleep(0)
169 Вызывает steps.append(2)
170 Операция — await loop.create_task(sub_task())
```

<a id="sym-2108612"></a>

## test_notification_on_call_later

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 201 · function

```
None test_notification_on_call_later(self)
```

AST · строки 201–210

```
202 Операция — """Ensure call_later() notifies."""
203 В контексте — with ( self._pollable_notifying_loop() as (loop, notification_handler), self._create_callback_and_args() as (callback, callback_args) )
207   Вызывает loop.call_later(0, callback, *callback_args)
209   Вызывает notification_handler.assert_called()
210   Вызывает loop.poll()
```

<a id="sym-2108613"></a>

## test_notification_on_call_soon

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 213 · function

```
None test_notification_on_call_soon(self)
```

AST · строки 213–221

```
214 Операция — """Ensure call_soon() notifies."""
215 В контексте — with ( self._pollable_notifying_loop() as (loop, notification_handler), self._create_callback_and_args() as (callback, callback_args) )
219   Вызывает loop.call_soon(callback, *callback_args)
220   Вызывает notification_handler.assert_called_once()
221   Вызывает loop.poll()
```

<a id="sym-2108614"></a>

## test_notification_on_call_at

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 224 · function

```
None test_notification_on_call_at(self)
```

AST · строки 224–232

```
225 Операция — """Ensure call_at() notifies."""
226 В контексте — with ( self._pollable_notifying_loop() as (loop, notification_handler), self._create_callback_and_args() as (callback, callback_args) )
230   Вызывает loop.call_at(loop.time(), callback, *callback_args)
231   Вызывает notification_handler.assert_called_once()
232   Вызывает loop.poll()
```

<a id="sym-2108615"></a>

## test_notification_on_create_task

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 235 · function

```
None test_notification_on_create_task(self)
```

AST · строки 235–242

```
236 Операция — """Ensure create_task() notifies."""
237 В контексте — with self._pollable_notifying_loop() as (loop, notification_handler)
238   Записывает в mock_coroutine значение mock.AsyncMock()
239   Записывает в task значение loop.create_task(mock_coroutine())
240   Вызывает notification_handler.assert_called_once()
241   Вызывает loop.poll()
242   Вызывает self.assertTrue(task.done())
```

<a id="sym-2108616"></a>

## test_notification_on_call_soon_threadsafe

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 245 · function

```
None test_notification_on_call_soon_threadsafe(self)
```

AST · строки 245–254

```
246 Операция — """Ensure call_soon_threadsafe() notifies."""
247 В контексте — with ( self._pollable_notifying_loop() as (loop, notification_handler), self._create_callback_and_args() as (callback, callback_args) )
251   Записывает в _ значение loop.call_soon_threadsafe(callback, *callback_args)
252   Вызывает notification_handler.assert_called_once()
253   Вызывает loop.poll()
254   Вызывает callback.assert_called_once_with(*callback_args)
```

<a id="sym-2108617"></a>

## test_notification_on_run_in_executor

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 257 · function

```
None test_notification_on_run_in_executor(self)
```

AST · строки 257–270

```
258 Операция — """Ensure run_in_executor() notifies."""
259 В контексте — with ( self._pollable_notifying_loop() as (loop, notification_handler), self._create_callback_and_args() as (callback, callback_args) )
263   В контексте — with ThreadPoolExecutor(max_workers=1) as executor
264     Записывает в result_future значение loop.run_in_executor( executor, callback, *callback_args )
267     Вызывает loop.poll()
268     Вызывает notification_handler.assert_called()
269     Вызывает self.assertTrue(result_future.done())
270     Вызывает callback.assert_called_once_with(*callback_args)
```

<a id="sym-2108618"></a>

## test_polling_from_another_thread_raises

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 273 · function

```
None test_polling_from_another_thread_raises(self)
```

AST · строки 273–280

```
274 Операция — """Ensure polling from another thread raises."""
275 В контексте — with self._pollable_loop() as loop
276   В контексте — with ThreadPoolExecutor(max_workers=1) as executor
277     Записывает в result_future значение executor.submit(loop.poll)
279   В контексте — with self.assertRaises(PollableEventLoopError)
280     Записывает в _ значение result_future.result()
```

<a id="sym-2108619"></a>

## _regular_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 284 · function

```
Generator[PollableEventLoop,None,None] _regular_loop()
```

AST · строки 284–287

```
285 Операция — """Context manager yielding a PollableEventLoop configured as a regular event loop."""
286 В контексте — with closing(PollableEventLoop(use_polling=False)) as loop
287   Передаёт управление итератору — yield loop
```

<a id="sym-2108620"></a>

## test_regular_run_forever_does_not_raise

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 290 · function

```
None test_regular_run_forever_does_not_raise(self)
```

AST · строки 290–294

```
291 Операция — """run_forever() must work normally on a non-pollable loop."""
292 В контексте — with self._regular_loop() as loop
293   Вызывает loop.call_soon(loop.stop)
294   Вызывает loop.run_forever()
```

<a id="sym-2108621"></a>

## test_regular_run_until_complete_does_not_raise

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 297 · function

```
None test_regular_run_until_complete_does_not_raise(self)
```

AST · строки 297–303

```
298 Операция — """run_until_complete() must work normally on a non-pollable loop."""
299 Вложенное определение — async def answer() -> int:
302 В контексте — with self._regular_loop() as loop
303   Вызывает self.assertEqual(loop.run_until_complete(answer()), 42)
```

<a id="sym-2108622"></a>

## test_regular_run_until_complete_does_not_raise::answer

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 299 · function

```
int test_regular_run_until_complete_does_not_raise::answer()
```

AST · строки 299–300

```
300 Возвращает 42
```

<a id="sym-2108623"></a>

## test_regular_pollable_thread_id

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 306 · function

```
test_regular_pollable_thread_id(self)
```

AST · строки 306–309

```
307 Операция — """non-pollable loop has no creator thread set."""
308 В контексте — with self._regular_loop() as loop
309   Вызывает self.assertIsNone(loop.poller_thread_id)
```

<a id="sym-2108624"></a>

## test_regular_is_running_or_pending

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 312 · function

```
test_regular_is_running_or_pending(self)
```

AST · строки 312–324

```
313 Операция — """is_running_or_pending() returns False when complete."""
314 В контексте — with ( self._regular_loop() as loop, self._create_callback_and_args() as (callback, callback_args) )
318   Вызывает self.assertFalse(loop.is_running_or_pending())
320   Записывает в _ значение loop.call_soon(callback, *callback_args)
321   Вызывает loop.call_soon(loop.stop)
322   Вызывает loop.run_forever()
324   Вызывает self.assertFalse(loop.is_running_or_pending())
```

<a id="sym-2108625"></a>

## test_regular_poll_raises

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_pollable_event_loop.py, строка 327 · function

```
None test_regular_poll_raises(self)
```

AST · строки 327–331

```
328 Операция — """poll() must raise on a non-pollable loop."""
329 В контексте — with self._regular_loop() as loop
330   В контексте — with self.assertRaises(PollableEventLoopError)
331     Вызывает loop.poll()
```

<a id="sym-2108626"></a>

## test_get_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_preconfigured_loop_runner.py, строка 21 · function

```
test_get_loop(self)
```

AST · строки 21–25

```
22 Операция — """Test getting the loop from the runner."""
23 В контексте — with create_loop() as loop
24   Записывает в runner значение PreconfiguredLoopRunner(loop)
25   Вызывает self.assertIs(runner.get_loop(), loop)
```

<a id="sym-2108627"></a>

## test_context_does_nothing

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_preconfigured_loop_runner.py, строка 28 · function

```
test_context_does_nothing(self)
```

AST · строки 28–34

```
29 Операция — """Ensure the context manager behavior does nothing."""
30 В контексте — with ( create_loop() as loop, PreconfiguredLoopRunner(loop) as runner )
34   Вызывает self.assertIs(runner.get_loop(), loop)
```

<a id="sym-2108628"></a>

## test_close_does_nothing

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_preconfigured_loop_runner.py, строка 37 · function

```
test_close_does_nothing(self)
```

AST · строки 37–47

```
38 Операция — """Ensure calling close on the runner does nothing."""
39 В контексте — with ( create_loop() as loop, mock.patch.object( loop, 'close', side_effect=loop.close ) as mock_close, PreconfiguredLoopRunner(loop) as runner )
46   Вызывает runner.close()
47   Вызывает mock_close.assert_not_called()
```

<a id="sym-2108629"></a>

## test_run

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_preconfigured_loop_runner.py, строка 50 · function

```
test_run(self)
```

AST · строки 50–61

```
51 Операция — """Test running a coroutine."""
52 В контексте — with ( create_loop() as loop, PreconfiguredLoopRunner(loop) as runner )
56   Записывает в expected_result значение 42
57   Записывает в async_mock значение mock.AsyncMock(return_value=expected_result)
58   Записывает в result значение run_on_thread_and_wait_for_completion( lambda: runner.run(async_mock()), loop )
61   Вызывает self.assertEqual(result, expected_result)
```

<a id="sym-2108630"></a>

## test_run_with_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_preconfigured_loop_runner.py, строка 64 · function

```
test_run_with_context(self)
```

AST · строки 64–92

```
65 Операция — """Test running a coroutine with custom contextvars"""
66 В контексте — with ( create_loop() as loop, PreconfiguredLoopRunner(loop) as runner )
70   Записывает в magic_contextvar_initial_value значение 42
71   Обновляет magic_contextvar операцией : ContextVar[int] = с ContextVar('magic')
72   Вызывает magic_contextvar.set(magic_contextvar_initial_value)
73   Записывает в context значение copy_context()
75   Вызывает self.assertIn(magic_contextvar, context)
76   Вызывает self.assertEqual( magic_contextvar.get(), magic_contextvar_initial_value )
80   Вложенное определение — async def _modify_context() -> int:
85   Записывает в result значение run_on_thread_and_wait_for_completion( lambda: runner.run(_modify_context(), context=context), loop )
88   Вызывает self.assertEqual(result, magic_contextvar_initial_value + 1)
90   Вызывает self.assertEqual( magic_contextvar.get(), magic_contextvar_initial_value )
```

<a id="sym-2108631"></a>

## test_run_with_context::_modify_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_preconfigured_loop_runner.py, строка 80 · function

```
int test_run_with_context::_modify_context()
```

AST · строки 80–83

```
81 Записывает в next_value значение magic_contextvar.get() + 1
82 Вызывает magic_contextvar.set(next_value)
83 Возвращает next_value
```

<a id="sym-2108632"></a>

## create_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 29 · function

```
Generator[PollableEventLoop,None,None] create_loop()
```

AST · строки 29–32

```
30 Операция — """Context manager yielding a pollable asyncio loop."""
31 В контексте — with closing(PollableEventLoop(use_polling=True)) as loop
32   Передаёт управление итератору — yield loop
```

<a id="sym-2108633"></a>

## poll_loop_until_future_is_complete

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 35 · function

```
None poll_loop_until_future_is_complete( loop: PollableEventLoop, future: Future[Any] )
```

AST · строки 35–54

```
38 Операция — """Poll a pollable loop and future until the future is complete.

    Args:
        loop: Loop to poll.
        future: Future to poll for completion.
    """
44 Записывает в poller значение TimeoutPoller( timedelta(seconds=10), poll_interval=timedelta(milliseconds=1), poll_retry_delay=timedelta(milliseconds=1), )
50 Вложенное определение — def _poll_until_complete() -> bool:
54 Вызывает poller.poll(_poll_until_complete)
```

<a id="sym-2108634"></a>

## poll_loop_until_future_is_complete::_poll_until_complete

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 50 · function

```
bool poll_loop_until_future_is_complete::_poll_until_complete()
```

AST · строки 50–52

```
51 Вызывает loop.poll()
52 Возвращает not future.done()
```

<a id="sym-2108635"></a>

## run_on_thread_and_wait_for_completion

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 59 · function

```
ResultT run_on_thread_and_wait_for_completion( func: Callable[[], ResultT], loop: PollableEventLoop )
```

AST · строки 59–78

```
62 Операция — """Run a callable on a thread and poll a loop for completion.

    Args:
        func: Callable to run on a thread that will schedule an execution on
            an asyncio loop.
        loop: Loop to poll.

    Returns:
        Result of the callable.
    """
72 Записывает в executor значение ThreadPoolExecutor(max_workers=1)
73 Защищённый блок — try
74   Записывает в result_future значение executor.submit(func)
75   Вызывает poll_loop_until_future_is_complete(loop, result_future)
76   Возвращает result_future.result()
77 finally
78   Вызывает executor.shutdown(wait=False)
```

<a id="sym-2108636"></a>

## test_run_coroutine

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 85 · function

```
test_run_coroutine(self)
```

AST · строки 85–92

```
86 Операция — """"Test running a coroutine."""
87 В контексте — with create_loop() as loop
88   Записывает в expected_result значение 42
89   Записывает в async_mock значение mock.AsyncMock(return_value=expected_result)
90   Записывает в result_future значение run_async_on_loop(loop, async_mock())
91   Вызывает poll_loop_until_future_is_complete(loop, result_future)
92   Вызывает self.assertEqual(result_future.result(), expected_result)
```

<a id="sym-2108637"></a>

## test_run_coroutine_that_is_cancelled

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 95 · function

```
test_run_coroutine_that_is_cancelled(self)
```

AST · строки 95–102

```
96 Операция — """"Test running a coroutine that is cancelled."""
97 В контексте — with create_loop() as loop
98   Записывает в async_mock значение mock.AsyncMock(side_effect=CancelledError)
99   Записывает в result_future значение run_async_on_loop(loop, async_mock())
100   Вызывает poll_loop_until_future_is_complete(loop, result_future)
101   В контексте — with self.assertRaises(ConcurrentFuturesCancelledError)
102     Записывает в _ значение result_future.result()
```

<a id="sym-2108638"></a>

## test_run_awaitable

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 105 · function

```
test_run_awaitable(self)
```

AST · строки 105–113

```
106 Операция — """"Test running an awaitable."""
107 В контексте — with create_loop() as loop
108   Записывает в expected_result значение 42
109   Записывает в awaitable значение loop.create_future()
110   Записывает в result_future значение run_async_on_loop(loop, awaitable)
111   Вызывает awaitable.set_result(expected_result)
112   Вызывает poll_loop_until_future_is_complete(loop, result_future)
113   Вызывает self.assertEqual(result_future.result(), expected_result)
```

<a id="sym-2108639"></a>

## test_run_with_contextvars

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 116 · function

```
test_run_with_contextvars(self)
```

AST · строки 116–133

```
117 Операция — """Test running with contextvars"""
118 В контексте — with create_loop() as loop
119   Обновляет context_val операцией : ContextVar[int] = с ContextVar('val')
120   Вызывает context_val.set(1)
122   Вложенное определение — async def modify_context() -> int:
126   Записывает в result_future значение run_async_on_loop( loop, modify_context(), context=copy_context() )
129   Вызывает poll_loop_until_future_is_complete(loop, result_future)
130   Вызывает self.assertEqual(result_future.result(), 2)
133   Вызывает self.assertEqual(context_val.get(), 1)
```

<a id="sym-2108640"></a>

## test_run_with_contextvars::modify_context

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 122 · function

```
int test_run_with_contextvars::modify_context()
```

AST · строки 122–124

```
123 Вызывает context_val.set(context_val.get() + 1)
124 Возвращает context_val.get()
```

<a id="sym-2108641"></a>

## test_run_from_current_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 140 · function

```
test_run_from_current_thread(self)
```

AST · строки 140–148

```
141 Операция — """Test running a function on the thread with the loop."""
142 В контексте — with create_loop() as loop
143   Вызывает set_event_loop(loop)
144   Записывает в expected_result значение 24
145   Записывает в mock_func значение mock.Mock(return_value=expected_result)
147   Записывает в result значение run_sync_on_loop(loop, mock_func)
148   Вызывает self.assertEqual(result, expected_result)
```

<a id="sym-2108642"></a>

## test_run_from_another_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_run_on_loop.py, строка 151 · function

```
test_run_from_another_thread(self)
```

AST · строки 151–160

```
152 Операция — """Test running a function on the loop from another thread."""
153 В контексте — with create_loop() as loop
154   Вызывает set_event_loop(loop)
155   Записывает в expected_result значение 12
156   Записывает в mock_func значение mock.Mock(return_value=expected_result)
157   Записывает в result значение run_on_thread_and_wait_for_completion( lambda: run_sync_on_loop(loop, mock_func), loop )
160   Вызывает self.assertEqual(result, expected_result)
```

<a id="sym-2108643"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 15 · function

```
__init__(self)
```

AST · строки 15–16

```
16 Записывает в self.timestamp значение 0.0
```

<a id="sym-2108644"></a>

## advance_time

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 18 · function

```
None advance_time(self, elapsed: timedelta)
```

AST · строки 18–24

```
19 Операция — """Advance time.

    Args:
        elapsed: Time to advance.
    """
24 Обновляет self.timestamp операцией += с elapsed.total_seconds()
```

<a id="sym-2108645"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 30 · function

```
__init__( self, timeout: timedelta, poll_interval: timedelta = timedelta(), poll_retry_delay: timedelta = timedelta(), wait: Callable[[float], None] | None = None )
```

AST · строки 30–40

```
35 Вызывает super().__init__( timeout, poll_interval=poll_interval, poll_retry_delay=poll_retry_delay, wait=wait )
39 Записывает в self._fake_perf_counter значение FakePerfCounter()
40 Записывает в self._perf_counter значение lambda: self._fake_perf_counter.timestamp
```

<a id="sym-2108646"></a>

## fake_perf_counter

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 43 · function

```
FakePerfCounter fake_perf_counter(self)
```

AST · строки 43–45

```
44 Операция — """Fake perf counter."""
45 Возвращает self._fake_perf_counter
```

<a id="sym-2108647"></a>

## from_timeout_poller

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 48 · function

```
('TimeoutPollerUsingFakePerfCounter') from_timeout_poller(cls, timeout_poller: TimeoutPoller)
```

AST · строки 48–61

```
51 Операция — """Construct an instance of this class from an existing poller.

    Args:
        timeout_poller: Poller to construct from.
    """
56 Возвращает cls( timeout_poller.timeout, poll_interval=timeout_poller.poll_interval, poll_retry_delay=timeout_poller.poll_retry_delay, wait=timeout_poller._wait # pylint: disable=protected-access )
```

<a id="sym-2108648"></a>

## create_timeout_poller

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 71 · function

```
TimeoutPoller create_timeout_poller( cls, retry_delay: timedelta = timedelta() )
```

AST · строки 71–82

```
74 Операция — """Create a test timeout poller.

    Args:
        retry_delay: Delay before trying to poll again.
    """
79 Возвращает TimeoutPoller( cls._TIMEOUT, poll_interval=cls._POLL_INTERVAL, poll_retry_delay=retry_delay )
```

<a id="sym-2108649"></a>

## test_init

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 84 · function

```
test_init(self)
```

AST · строки 84–92

```
85 Операция — """Test initialization."""
86 Записывает в poller значение self.create_timeout_poller()
87 Вызывает self.assertEqual(poller.timeout, self._TIMEOUT)
88 Вызывает self.assertEqual(poller.poll_interval, self._POLL_INTERVAL)
92 Вызывает self.assertIsInstance(poller._perf_counter(), float)
```

<a id="sym-2108650"></a>

## test_poll_until_complete

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 94 · function

```
test_poll_until_complete(self)
```

AST · строки 94–99

```
95 Операция — """Test polling until a callable is complete."""
96 Записывает в poller значение self.create_timeout_poller()
97 Записывает в mock_pollable значение mock.Mock(side_effect=[True, False])
98 Вызывает poller.poll(mock_pollable)
99 Вызывает mock_pollable.assert_has_calls([mock.call()] * 2)
```

<a id="sym-2108651"></a>

## test_poll_until_timeout

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 101 · function

```
test_poll_until_timeout(self)
```

AST · строки 101–119

```
102 Операция — """Test polling until a timeout is reached."""
103 Записывает в poller значение TimeoutPollerUsingFakePerfCounter.from_timeout_poller( self.create_timeout_poller() )
107 Записывает в number_of_times_to_poll значение 4
109 Вложенное определение — def _pollable_that_advances_time() -> bool:
115 Записывает в mock_pollable значение mock.Mock(side_effect=_pollable_that_advances_time)
116 Вызывает poller.poll(mock_pollable)
117 Вызывает mock_pollable.assert_has_calls( [mock.call()] * number_of_times_to_poll )
```

<a id="sym-2108652"></a>

## test_poll_until_timeout::_pollable_that_advances_time

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 109 · function

```
bool test_poll_until_timeout::_pollable_that_advances_time()
```

AST · строки 109–113

```
110 Вызывает poller.fake_perf_counter.advance_time( self._TIMEOUT / number_of_times_to_poll )
113 Возвращает True
```

<a id="sym-2108653"></a>

## test_poll_waits

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 121 · function

```
test_poll_waits(self)
```

AST · строки 121–132

```
122 Операция — """Ensure each poll attempt waits"""
123 Записывает в poller значение self.create_timeout_poller()
124 В контексте — with mock.patch.object( # pylint: disable-next=protected-access poller, '_wait', side_effect=poller._wait ) as mock_sleep
128   Записывает в mock_pollable значение mock.Mock(side_effect=[True, False])
129   Вызывает poller.poll(mock_pollable)
130   Вызывает mock_sleep.assert_called_once_with( self._POLL_INTERVAL.total_seconds() )
```

<a id="sym-2108654"></a>

## test_poll_retries

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 134 · function

```
test_poll_retries(self)
```

AST · строки 134–165

```
135 Операция — """Ensure polling retries once after the pollable returns False."""
136 Записывает в poller значение self.create_timeout_poller( retry_delay=timedelta(milliseconds=1) )
139 В контексте — with mock.patch.object( # pylint: disable-next=protected-access poller, '_wait', side_effect=poller._wait ) as mock_sleep
143   Записывает в poll_attempt_results значение [ True, False, # Should retry True, False, # Should retry False, # Should stop retrying. ]
150   Записывает в mock_pollable значение mock.Mock(side_effect=poll_attempt_results)
151   Вызывает poller.poll(mock_pollable)
152   Вызывает mock_pollable.assert_has_calls( [mock.call()] * len(poll_attempt_results) )
155   Вызывает mock_sleep.assert_has_calls( [ mock.call(sleep_time.total_seconds()) for sleep_time in ( poller.poll_interval, poller.poll_retry_delay, poller.poll_interval, poller.poll_retry_delay, ) ] )
```

<a id="sym-2108655"></a>

## test_set_wait

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_timeout_poller.py, строка 167 · function

```
test_set_wait(self)
```

AST · строки 167–175

```
168 Операция — """Test setting the wait method after initialization."""
169 Записывает в poller значение self.create_timeout_poller()
170 Записывает в mock_wait значение mock.Mock()
171 Вызывает poller.set_wait(wait=mock_wait)
172 Вызывает mock_wait.assert_not_called()
174 Вызывает poller.poll(mock.Mock())
175 Вызывает mock_wait.assert_called()
```

<a id="sym-2108656"></a>

## test_with_no_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_utilities.py, строка 17 · function

```
test_with_no_loop(self)
```

AST · строки 17–19

```
18 Операция — """Test getting the event loop from a thread with none."""
19 Вызывает self.assertIsNone(get_event_loop_or_none())
```

<a id="sym-2108657"></a>

## test_with_a_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_utilities.py, строка 22 · function

```
test_with_a_loop(self)
```

AST · строки 22–28

```
23 Операция — """Test getting the event loop from a thread with one set."""
25 Вложенное определение — async def has_event_loop():
28 Вызывает run(has_event_loop())
```

<a id="sym-2108658"></a>

## test_with_a_loop::has_event_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_asyncio/test_utilities.py, строка 25 · function

```
test_with_a_loop::has_event_loop()
```

AST · строки 25–26

```
26 Вызывает self.assertIsNotNone(get_event_loop_or_none())
```

<a id="sym-2108659"></a>

## setUpClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 13 · function

```
setUpClass(cls)
```

AST · строки 13–14

```
14 Записывает в cls._class_is_set_up значение True
```

<a id="sym-2108660"></a>

## tearDownClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 17 · function

```
tearDownClass(cls)
```

AST · строки 17–18

```
18 Записывает в cls._class_is_set_up значение False
```

<a id="sym-2108661"></a>

## setUp

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 20 · function

```
setUp(self)
```

AST · строки 20–21

```
21 Записывает в self._is_set_up значение True
```

<a id="sym-2108662"></a>

## tearDown

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 23 · function

```
tearDown(self)
```

AST · строки 23–24

```
24 Записывает в self._is_set_up значение False
```

<a id="sym-2108663"></a>

## test_succeed

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 26 · function

```
test_succeed(self)
```

AST · строки 26–29

```
27 Операция — """Ensures the test case is set up."""
28 Вызывает self.assertTrue(self._is_set_up)
29 Вызывает self.assertTrue(self._class_is_set_up)
```

<a id="sym-2108664"></a>

## test_fail

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 35 · function

```
test_fail(self)
```

AST · строки 35–37

```
36 Операция — """Fails"""
37 Вызывает self.assertTrue(False)
```

<a id="sym-2108665"></a>

## test_error

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 39 · function

```
test_error(self)
```

AST · строки 39–41

```
40 Операция — """Causes error"""
41 Вызывает eval('1 = 2')
```

<a id="sym-2108666"></a>

## asyncSetUp

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 47 · function

```
asyncSetUp(self)
```

AST · строки 47–48

```
48 Записывает в self._is_set_up значение True
```

<a id="sym-2108667"></a>

## asyncTearDown

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 50 · function

```
asyncTearDown(self)
```

AST · строки 50–51

```
51 Записывает в self._is_set_up значение False
```

<a id="sym-2108668"></a>

## test_async

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/_unittest_runner_test_cases.py, строка 53 · function

```
test_async(self)
```

AST · строки 53–56

```
54 Операция — """Ensure the test case is set up."""
55 Операция — await sleep(0.0)
56 Вызывает self.assertTrue(self._is_set_up)
```

<a id="sym-2108669"></a>

## create_temp_folder

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/automation.py, строка 14 · function

```
Iterator[str] create_temp_folder()
```

AST · строки 14–36

```
15 Операция — """Yields a unique automation folder; tears it down on exit.

    Mounts the automation point on first entry and unmounts on exit. Reentrant
    use is rejected; share one folder across nested setup instead.
    """
20 Операция — global _mount_point_active
21 Операция — assert not _mount_point_active, ( 'create_temp_folder() called while already active — ' 'use a single shared folder instead of nesting.')
24 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
25 Операция — assert eas
26 Записывает в test_folder значение f'{AUTOMATION_MOUNT_POINT}{str(uuid.uuid4())}/'
27 Записывает в _mount_point_active значение True
28 Вызывает unreal.AutomationUtilsBlueprintLibrary.add_automation_mount_point(AUTOMATION_MOUNT_POINT)
29 Защищённый блок — try
30   Вызывает eas.make_directory(test_folder)
31   Передаёт управление итератору — yield test_folder
32 finally
33   Если eas.does_directory_exist(test_folder)
34     Вызывает eas.delete_directory(test_folder)
35   Вызывает unreal.AutomationUtilsBlueprintLibrary.remove_automation_mount_point(AUTOMATION_MOUNT_POINT)
36   Записывает в _mount_point_active значение False
```

<a id="sym-2108670"></a>

## hello_world

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 47 · function

```
str hello_world(msg: str)
```

AST · строки 47–56

```
48 Операция — """Demo hello tool function.

    Args:
        msg: Message to display to the world.

    Returns:
        String to be displayed.
    """
56 Возвращает f'Hello, world! {msg} from demo toolset'
```

<a id="sym-2108671"></a>

## hello_many_worlds

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 60 · function

```
int hello_many_worlds(msg: str, world_count: int = 42)
```

AST · строки 60–70

```
61 Операция — """Demo hello tool function.

    Args:
        msg: Message to display to the world.
        world_count: How many worlds to greet.  Defaults to 42.

    Returns:
        Number of worlds greeted.
    """
70 Возвращает world_count
```

<a id="sym-2108672"></a>

## hello_struct

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 74 · function

```
ToolsetTestOutput hello_struct(test_input: ToolsetTestInput)
```

AST · строки 74–94

```
75 Операция — """Demo function with ustruct input/output.

    Args:
        test_input: An input struct.  If 'value_1' is set to 'fail',
        'success' will be set to False in the output

    Returns:
        An output struct.

    """
85 Записывает в output значение ToolsetTestOutput()
86 Если test_input.value_1 == 'fail'
87   Записывает в output.success значение False
88   Записывает в output.a_number значение -1.0
89   Записывает в output.many_results значение []
90 Иначе
91   Записывает в output.success значение True
92   Записывает в output.a_number значение 42.0
93   Записывает в output.many_results значение ['a', 'b', 'c']
94 Возвращает output
```

<a id="sym-2108673"></a>

## hello_void

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 98 · function

```
None hello_void()
```

AST · строки 98–99

```
99 Операция — """Demo function that takes no params and returns nothing."""
```

<a id="sym-2108674"></a>

## hello_list

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 103 · function

```
list[str] hello_list(input: list[str])
```

AST · строки 103–105

```
104 Операция — """Demo function that takes a list and returns a list."""
105 Возвращает input
```

<a id="sym-2108675"></a>

## hello_dict

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 109 · function

```
dict[str,float] hello_dict(input: dict[str, float])
```

AST · строки 109–111

```
110 Операция — """Demo function that takes a dict and returns a dict."""
111 Возвращает input
```

<a id="sym-2108676"></a>

## hello_set

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 115 · function

```
set[float] hello_set(input: set[float])
```

AST · строки 115–117

```
116 Операция — """Demo function that takes a set and returns a set."""
117 Возвращает input
```

<a id="sym-2108677"></a>

## hello_optional

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 121 · function

```
float|None hello_optional(input: float | None = None)
```

AST · строки 121–123

```
122 Операция — """Demo function that has an optional input."""
123 Возвращает input
```

<a id="sym-2108678"></a>

## hello_object

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 127 · function

```
unreal.Object hello_object(input: unreal.Object)
```

AST · строки 127–129

```
128 Операция — """Demo function that has an Object input."""
129 Возвращает input
```

<a id="sym-2108679"></a>

## bad_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 137 · function

```
int bad_tool(msg: str)
```

AST · строки 137–139

```
138 Операция — """Raises error when called."""
139 Выбрасывает исключение — raise NameError('Bad tool bad')
```

<a id="sym-2108680"></a>

## bad_typed_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 143 · function

```
int bad_typed_tool(msg: str)
```

AST · строки 143–152

```
144 Операция — """Raises errors at scripting layer when called.

    Abuse the type annotations to tell the Python scripting layer that the
    return value will be an integer, but returning None, in order to force
    the Python scripting layer to throw exceptions when trying to convert a
    Python NoneType value to a native Unreal integer type property.

    """
152 Возвращает None
```

<a id="sym-2108681"></a>

## takes_uobject

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 156 · function

```
None takes_uobject(obj: unreal.Object)
```

AST · строки 156–158

```
157 Операция — """Takes UObject param."""
158 Завершает вызов без значения
```

<a id="sym-2108682"></a>

## takes_optional_uobject

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 162 · function

```
None takes_optional_uobject(obj: unreal.Object | None)
```

AST · строки 162–164

```
163 Операция — """Takes optional UObject param."""
164 Завершает вызов без значения
```

<a id="sym-2108683"></a>

## takes_uclass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 168 · function

```
None takes_uclass(obj: unreal.Class)
```

AST · строки 168–170

```
169 Операция — """Takes UClass param."""
170 Завершает вызов без значения
```

<a id="sym-2108684"></a>

## takes_actor

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/demo_toolset.py, строка 174 · function

```
None takes_actor(obj: unreal.Actor)
```

AST · строки 174–176

```
175 Операция — """Takes Actor param."""
176 Завершает вызов без значения
```

<a id="sym-2108685"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 38 · function

```
__init__(self)
```

AST · строки 38–47

```
39 Операция — """Initialize the instance."""
40 Вызывает super().__init__()
41 Записывает в self._timeout_poller значение TimeoutPoller( self._MAXIMUM_TICK_TIME, poll_retry_delay=self._RETRY_DELAY )
44 Записывает в self._event_loop_manager_exit_stack значение ExitStack()
45 Обновляет self._scheduled операцией : deque[Coroutine[None, None, None]] = с deque()
46 Обновляет self._pending_task операцией : Task[Any] | None = с None
47 Записывает в self._event_loop_manager значение EditorEventLoopManager()
```

<a id="sym-2108686"></a>

## schedule

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 49 · function

```
None schedule(self, coroutine: Coroutine[None, None, None])
```

AST · строки 49–59

```
50 Операция — """Schedule a coroutine to be executed.

    When calling from the editor thread the coroutine may be executed
    immediately.

    Args:
        coroutine: Coroutine to execute.
    """
58 Вызывает self._scheduled.append(coroutine)
59 Вызывает self._subscribe_to_and_maybe_fire_tick()
```

<a id="sym-2108687"></a>

## loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 62 · function

```
AbstractEventLoop loop(self)
```

AST · строки 62–64

```
63 Операция — """Event loop that run asyncio tasks on the editor thread."""
64 Возвращает self._event_loop_manager.loop
```

<a id="sym-2108688"></a>

## _on_register

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 66 · function

```
None _on_register(self)
```

AST · строки 66–70

```
67 Операция — """Register the asyncio event loop manager."""
68 Вызывает self._event_loop_manager_exit_stack.close()
69 Вызывает self._event_loop_manager_exit_stack.enter_context( self._event_loop_manager)
```

<a id="sym-2108689"></a>

## _on_unregister

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 72 · function

```
None _on_unregister(self)
```

AST · строки 72–74

```
73 Операция — """Clean up the asyncio event loop manager."""
74 Вызывает self._event_loop_manager_exit_stack.close()
```

<a id="sym-2108690"></a>

## _on_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 76 · function

```
None _on_tick(self, delta_time: float)
```

AST · строки 76–79

```
77 Операция — """Execute a batch of commands until _MAXIMUM_TICK_TIME."""
78 Записывает в _ значение delta_time
79 Вызывает self._timeout_poller.poll(self._execute_next_or_poll)
```

<a id="sym-2108691"></a>

## _execute_next_or_poll

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 81 · function

```
bool _execute_next_or_poll(self)
```

AST · строки 81–100

```
82 Операция — """Execute the next scheduled coroutine or poll for completion.

    Returns:
        True if a coroutine was scheduled or completed, False otherwise.
    """
87 Если self._pending_task
88   Вызывает self._event_loop_manager.loop.poll()
89   Если not self._pending_task.done()
90     Возвращает False
91   Записывает в self._pending_task значение None
93 Защищённый блок — try
94   Записывает в coroutine значение self._scheduled.popleft()
95   Обработчик исключения — except IndexError
96     Вызывает self._unsubscribe_from_tick()
97     Возвращает False
98 Записывает в self._pending_task значение self.loop.create_task(coroutine)
99 Вызывает self._event_loop_manager.loop.poll()
100 Возвращает True
```

<a id="sym-2108692"></a>

## get_or_create

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 103 · function

```
'EditorThreadCoroutineExecutor' get_or_create(cls)
```

AST · строки 103–111

```
104 Операция — """Get or create a global instance of this executor."""
105 В контексте — with cls._instance_lock
106   Записывает в instance значение cls._instance
107   Если instance is None
108     Записывает в instance значение cls._instance_exit_stack.enter_context(cls())
109     Вызывает atexit.register(cls._instance_exit_stack.close)
110     Записывает в cls._instance значение instance
111   Возвращает instance
```

<a id="sym-2108693"></a>

## close

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/editor_thread_coroutine_executor.py, строка 114 · function

```
None close(cls)
```

AST · строки 114–119

```
115 Операция — """Destroy the global instance."""
116 В контексте — with cls._instance_lock
117   Вызывает atexit.unregister(cls._instance_exit_stack.close)
118   Вызывает cls._instance_exit_stack.close()
119   Записывает в cls._instance значение None
```

<a id="sym-2108694"></a>

## _build_command

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/reload_remote.py, строка 21 · function

```
str _build_command(package_name: str)
```

AST · строки 21–26

```
22 Возвращает '\n'.join([ f'import {package_name}', 'import toolset_registry', f'toolset_registry.reload_module({package_name})', ])
```

<a id="sym-2108695"></a>

## _run_remote_with

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/reload_remote.py, строка 29 · function

```
int _run_remote_with(ue_remote: types.ModuleType, package_name: str, timeout: int = 30)
```

AST · строки 29–73

```
30 Операция — """Run reload using the provided remote execution module.

    Separated from run_remote() to allow testing with a fake ue_remote.
    Returns 0 on success, 1 on failure.
    """
35 Записывает в command значение _build_command(package_name)
37 Записывает в remote значение ue_remote.RemoteExecution()
38 Вызывает remote.start()
40 Вызывает print('Waiting for Unreal Editor', end='', flush=True)
41 Записывает в deadline значение time.monotonic() + timeout
42 Цикл с условием — while not remote.remote_nodes
43   Если time.monotonic() > deadline
44     Вызывает print()
45     Вызывает print('Error: Timed out waiting for a remote node.', file=sys.stderr)
46     Вызывает print( 'Make sure Remote Execution is enabled: ' 'Edit -> Project Settings -> Plugins -> Python -> Enable Remote Execution', file=sys.stderr, )
51     Вызывает remote.stop()
52     Возвращает 1
53   Вызывает time.sleep(1)
54   Вызывает print('.', end='', flush=True)
55 Вызывает print(' connected.')
57 Вызывает print(f'Reloading {package_name}...', flush=True)
58 Защищённый блок — try
59   Вызывает remote.open_command_connection(remote.remote_nodes[0]['node_id'])
60   Записывает в result значение remote.run_command(command, exec_mode=ue_remote.MODE_EXEC_FILE)
61   Записывает в output значение ''.join( item.get('output', '') for item in result.get('output', []) )
64   Вызывает print(output, end='')
65   Обработчик исключения — except Exception as e
66     Вызывает print(f'Error: {e}', file=sys.stderr)
67     Возвращает 1
68 finally
69   Вызывает remote.close_command_connection()
70   Вызывает remote.stop()
72 Вызывает print('Done.')
73 Возвращает 0
```

<a id="sym-2108696"></a>

## run_remote

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/reload_remote.py, строка 76 · function

```
int run_remote(package_name: str, timeout: int = 30)
```

AST · строки 76–108

```
77 Операция — """Connect to the running Unreal Editor and reload the given package.

    Returns 0 on success, 1 on failure.
    """
81 Записывает в repo_root значение next( (p for p in Path(__file__).resolve().parents if (p / 'Engine').is_dir()), None, )
85 Если repo_root is None
86   Вызывает print( f'Error: Could not locate repo root (directory containing Engine) ' f'searching upward from {Path(__file__).resolve()}', file=sys.stderr, )
91   Возвращает 1
93 Записывает в remote_exec_path значение ( repo_root / 'Engine/Plugins/Experimental/PythonScriptPlugin/Content/Python' )
96 Вызывает sys.path.insert(0, str(remote_exec_path))
97 Защищённый блок — try
98   Операция — import remote_execution as ue_remote
99   Обработчик исключения — except ImportError
100     Вызывает print( f'Error: Could not import remote_execution from:\n  {remote_exec_path}', file=sys.stderr, )
104     Возвращает 1
105 finally
106   Вызывает sys.path.remove(str(remote_exec_path))
108 Возвращает _run_remote_with(ue_remote, package_name, timeout)
```

<a id="sym-2108697"></a>

## main

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/reload_remote.py, строка 111 · function

```
main()
```

AST · строки 111–130

```
112 Записывает в parser значение argparse.ArgumentParser( description='Reload a toolset package in a running Unreal Editor via Remote Execution.', formatter_class=argparse.RawDescriptionHelpFormatter, epilog=__doc__, )
117 Вызывает parser.add_argument( 'package', metavar='PACKAGE', help='Python package to reload (e.g. toolset_registry, animation_toolset).', )
122 Вызывает parser.add_argument( '--timeout', type=int, default=30, metavar='SECONDS', help='How long to wait for the Unreal Editor to respond (default: 30).', )
129 Записывает в args значение parser.parse_args()
130 Вызывает sys.exit(run_remote(args.package, args.timeout))
```

<a id="sym-2108698"></a>

## test_toolset_name

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_demo_toolset.py, строка 17 · function

```
test_toolset_name(self)
```

AST · строки 17–47

```
18 Операция — """Test that toolset name is properly generated.

    Name should match what is generated by
    FToolsetLibraryWrapper::GetToolsetClassName from the class metadata.

    """
25 Записывает в registry значение unreal.ToolsetRegistry
26 Записывает в schema_string значение registry.get_toolset_json_schema(DemoPythonToolset)
27 Записывает в schema значение json.loads(schema_string)
28 Записывает в toolset_name значение schema['name']
30 Записывает в uclass значение DemoPythonToolset.static_class()
31 Записывает в class_name значение uclass.get_name()
32 Записывает в package_name значение uclass.get_outer().get_name()
34 Записывает в toolset_name_parts значение toolset_name.split('.')
35 Вызывает self.assertTrue(len(toolset_name_parts) > 1)
36 Записывает в package_parts значение package_name.split('/')
37 Вызывает self.assertTrue(len(package_parts) > 1)
40 Вызывает self.assertEqual(toolset_name_parts[-1], class_name)
43 Вызывает self.assertEqual(toolset_name_parts[-2] + '_PY', package_parts[-1])
46 Записывает в toolset_qualifier_sublist_repr значение '/'.join(toolset_name_parts[0:-1])
47 Вызывает self.assertTrue(package_name.find(toolset_qualifier_sublist_repr) > 0)
```

<a id="sym-2108699"></a>

## test_get_schema

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_demo_toolset.py, строка 49 · function

```
test_get_schema(self)
```

AST · строки 49–366

```
50 Операция — """Test that schema is properly generated."""
51 Записывает в registry значение unreal.ToolsetRegistry
52 Записывает в schema_string значение registry.get_toolset_json_schema(DemoPythonToolset.static_class())
53 Записывает в schema значение json.loads(schema_string)
54 Вызывает self.assertEqual(schema['name'], DEMO_TOOLSET_NAME)
55 Вызывает self.assertEqual(schema['version'], '1.0')
56 Вызывает self.assertEqual(schema['description'], DemoPythonToolset.__doc__)
57 Записывает в expected_tool_schemas значение { f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_world.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_world.__name__}', 'description': DemoPythonToolset.hello_world.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'msg': { 'type': 'string' } }, 'required': [ 'msg' ] }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'string' } }, 'required': [ 'returnValue' ] } }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_many_worlds.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_many_worlds.__name__}', 'description': DemoPythonToolset.hello_many_worlds.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'msg': { 'type': 'string' }, "world_count": { "type": "integer", "default": 42 } }, 'required': [ 'msg' ] }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'integer' } }, 'required': [ 'returnValue' ] } }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_struct.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_struct.__name__}', 'description': DemoPythonToolset.hello_struct.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'test_input': { 'type': 'object', 'title': 'ToolsetTestInput', 'properties': { 'kind_of_input': { 'type': 'string', 'title': 'SomeKindOfEnum', 'enum': [ 'ValueOne', 'ValueTwo', 'ValueThree' ] }, 'value_2': { 'type': 'integer', 'minimum': 0, 'maximum': 50 }, 'value_1': { 'type': 'string', 'description': 'Input string' } }, 'required': [ 'kind_of_input', 'value_2', 'value_1' ] } }, 'required': [ 'test_input' ] }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'object', 'title': 'ToolsetTestOutput', 'properties': { 'many_results': { 'type': 'array', 'items': { 'type': 'string' } }, 'a_number': { 'type': 'number' }, 'success': { 'type': 'boolean' } }, 'required': [ 'many_results', 'a_number', 'success' ] } }, 'required': [ 'returnValue' ] } }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_void.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_void.__name__}', 'description': DemoPythonToolset.hello_void.__doc__.strip(), 'inputSchema': { 'type': 'object', }, }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_list.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_list.__name__}', 'description': DemoPythonToolset.hello_list.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'input': { 'type': 'array', 'items': { 'type': 'string' } } }, 'required': [ 'input' ] }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'array', 'items': { 'type': 'string' } } }, 'required': [ 'returnValue' ] } }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_dict.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_dict.__name__}', 'description': DemoPythonToolset.hello_dict.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'input': { 'type': 'object', 'additionalProperties': { 'type': 'number' } } }, 'required': [ 'input' ] }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'object', 'additionalProperties': { 'type': 'number' } } }, 'required': [ 'returnValue' ] } }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_set.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_set.__name__}', 'description': DemoPythonToolset.hello_set.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'input': { 'type': 'array', 'items': { 'type': 'number' }, 'uniqueItems': True } }, 'required': [ 'input' ] }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'array', 'items': { 'type': 'number' }, 'uniqueItems': True } }, 'required': [ 'returnValue' ] } }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_optional.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_optional.__name__}', 'description': DemoPythonToolset.hello_optional.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'input': { 'type': 'number', 'default': None } }, }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'number' } } } }, f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_object.__name__}' : { 'name': f'{DEMO_TOOLSET_NAME}.{DemoPythonToolset.hello_object.__name__}', 'description': DemoPythonToolset.hello_object.__doc__.strip(), 'inputSchema': { 'type': 'object', 'properties': { 'input': { 'type': 'object', 'title': '/Script/CoreUObject.Object', 'description': 'Represents a reference to a UObject or UClass.', 'properties': { 'refPath': { 'type': 'string', 'description': 'The reference stored as a soft path string.' }, }, 'required': [ 'refPath' ] } }, 'required': [ 'input' ] }, 'outputSchema': { 'type': 'object', 'properties': { 'returnValue': { 'type': 'object', 'title': '/Script/CoreUObject.Object', 'description': 'Represents a reference to a UObject or UClass.', 'properties': { 'refPath': { 'type': 'string', 'description': 'The reference stored as a soft path string.' }, }, 'required': [ 'refPath', ] } }, 'required': [ 'returnValue' ] } }, }
361 Записывает в self.maxDiff значение None
362 Цикл — for tool_schema in schema['tools']
363   Записывает в tool_name значение tool_schema['name']
364   Записывает в expected_schema значение expected_tool_schemas[tool_name]
365   Вызывает self.assertDictEqual(tool_schema, expected_schema, f'Mismatch in expected schema for {tool_name}')
```

<a id="sym-2108700"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 33 · function

```
__init__(self)
```

AST · строки 33–46

```
34 Операция — """Override perf counter and event loop manager for testing."""
35 Вызывает super().__init__()
36 Записывает в self._timeout_poller значение ( TimeoutPollerUsingFakePerfCounter.from_timeout_poller( self._timeout_poller ) )
42 Операция — assert isinstance(self._event_loop_manager, EditorEventLoopManager)
43 Записывает в self._event_loop_manager значение cast( EditorEventLoopManager, _ReferenceCountedEditorEventLoopManager() )
```

<a id="sym-2108701"></a>

## fake_perf_counter

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 49 · function

```
FakePerfCounter fake_perf_counter(self)
```

AST · строки 49–54

```
50 Операция — """Fake perf counter."""
51 Операция — assert isinstance( self._timeout_poller, TimeoutPollerUsingFakePerfCounter )
54 Возвращает self._timeout_poller.fake_perf_counter
```

<a id="sym-2108702"></a>

## _on_tick

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 56 · function

```
None _on_tick(self, delta_time: float)
```

AST · строки 56–59

```
57 Операция — """Execute a batch of commands and advance time."""
58 Вызывает super()._on_tick(delta_time)
59 Вызывает self.fake_perf_counter.advance_time(timedelta(seconds=delta_time))
```

<a id="sym-2108703"></a>

## create

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 63 · function

```
(Generator[tuple['CustomThreadCoroutineExecutor',FakeTickableUnrealModule,mock.Mock,mock.Mock],None,None]) create(cls, main_thread_ident: int | None = None)
```

AST · строки 63–100

```
74 Операция — """Create a custom thread coroutine executor.

    Args:
        main_thread_ident: ID of the thread to treat as the main thread.
            If this isn't specified the current thread is used.

    Yield:
        (executor, unreal, get_main_thread_ident_mock,
        get_current_thread_ident_mock) where executor is the coroutine
        executor that has entered its context, unreal is the fake unreal
        module that can be used to tick the executor, get_main_thread_ident
        and get_current_thread_ident are mocks that return the main and
        current thread IDs.
    """
88 В контексте — with ( configure_editor_thread_ticker( main_thread_ident=main_thread_ident ) as ( fake_unreal, get_main_thread_ident_mock, get_current_thread_ident_mock ), cls() as executor )
97   Передаёт управление итератору — yield ( executor, fake_unreal, get_main_thread_ident_mock, get_current_thread_ident_mock )
```

<a id="sym-2108704"></a>

## _get_current_thread_ident

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 107 · function

```
int _get_current_thread_ident()
```

AST · строки 107–111

```
108 Операция — """Return the current thread's identifier"""
109 Записывает в thread значение current_thread()
110 Операция — assert thread.ident is not None
111 Возвращает thread.ident
```

<a id="sym-2108705"></a>

## _get_fake_thread_ident

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 114 · function

```
int _get_fake_thread_ident(cls)
```

AST · строки 114–116

```
115 Операция — """Return a fake thread identifier."""
116 Возвращает cls._get_current_thread_ident() + 1
```

<a id="sym-2108706"></a>

## test_schedule_from_editor_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 119 · function

```
test_schedule_from_editor_thread(self)
```

AST · строки 119–130

```
120 Операция — """Test scheduling from the editor thread."""
121 В контексте — with CustomThreadCoroutineExecutor.create() as (executor, _, _, _)
122   Записывает в callable_mock1 значение mock.AsyncMock()
123   Вызывает executor.schedule(callable_mock1())
124   Вызывает callable_mock1.assert_awaited_once_with()
126   Записывает в callable_mock2 значение mock.AsyncMock()
127   Вызывает executor.schedule(callable_mock2())
128   Вызывает callable_mock2.assert_awaited_once_with()
129 Вызывает callable_mock1.assert_awaited_once_with()
130 Вызывает callable_mock2.assert_awaited_once_with()
```

<a id="sym-2108707"></a>

## test_can_run_asyncio_tasks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 133 · function

```
test_can_run_asyncio_tasks(self)
```

AST · строки 133–150

```
134 Операция — """Ensure asyncio tasks can be executed using the executor's loop"""
135 В контексте — with CustomThreadCoroutineExecutor.create() as ( executor, fake_unreal, _, get_current_thread_ident_mock ): # Schedule from another thread.
139   Записывает в get_current_thread_ident_mock.return_value значение ( self._get_fake_thread_ident() )
142   Записывает в callable_mock значение mock.Mock()
143   Вызывает executor.loop.call_soon(callable_mock)
146   Записывает в get_current_thread_ident_mock.return_value значение ( self._get_current_thread_ident() )
149   Вызывает fake_unreal.tick()
150   Вызывает callable_mock.assert_called_once_with()
```

<a id="sym-2108708"></a>

## test_schedule_from_background_thread

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 153 · function

```
test_schedule_from_background_thread(self)
```

AST · строки 153–183

```
154 Операция — """Test scheduling from a background thread."""
155 В контексте — with ( CustomThreadCoroutineExecutor.create( main_thread_ident=self._get_fake_thread_ident() ) as (executor, fake_unreal, _, get_current_thread_ident_mock), ): # Only allow one execution per tick. # pylint: disable=protected-access
162   Записывает в executor._timeout_poller._timeout_in_seconds значение 0
164   Записывает в callable_mock1 значение mock.AsyncMock()
165   Записывает в callable_mock2 значение mock.AsyncMock()
166   Вызывает executor.schedule(callable_mock1())
167   Вызывает executor.schedule(callable_mock2())
168   Вызывает callable_mock1.assert_not_awaited()
169   Вызывает callable_mock2.assert_not_awaited()
172   Записывает в get_current_thread_ident_mock.return_value значение ( self._get_fake_thread_ident() )
175   Вызывает fake_unreal.tick()
176   Вызывает callable_mock1.assert_awaited_once_with()
177   Вызывает callable_mock2.assert_not_awaited()
179   Вызывает fake_unreal.tick()
180   Вызывает callable_mock1.assert_awaited_once_with()
181   Вызывает callable_mock2.assert_awaited_once_with()
182 Вызывает callable_mock1.assert_awaited_once_with()
183 Вызывает callable_mock2.assert_awaited_once_with()
```

<a id="sym-2108709"></a>

## _create_one_second_coroutine

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 185 · function

```
mock.AsyncMock _create_one_second_coroutine( self, fake_perf_counter: FakePerfCounter )
```

AST · строки 185–197

```
188 Операция — """Create an async mock that advances the performance counter 1 second.

    Args:
        fake_perf_counter: Fake performance counter to advance.
    """
193 Возвращает mock.AsyncMock( side_effect=( lambda: fake_perf_counter.advance_time(timedelta(seconds=1.0)) ) )
```

<a id="sym-2108710"></a>

## test_schedule_within_deadline

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 200 · function

```
test_schedule_within_deadline(self)
```

AST · строки 200–228

```
201 Операция — """Test execution of scheduled commands within a deadline."""
202 В контексте — with CustomThreadCoroutineExecutor.create( main_thread_ident=self._get_fake_thread_ident() ) as (executor, fake_unreal, _, get_current_thread_ident_mock): # pylint: disable=protected-access
206   Записывает в executor._timeout_poller._timeout_in_seconds значение 1.5
207   Записывает в callable_mock1 значение self._create_one_second_coroutine( executor.fake_perf_counter )
210   Записывает в callable_mock2 значение self._create_one_second_coroutine( executor.fake_perf_counter )
213   Записывает в callable_mock3 значение self._create_one_second_coroutine( executor.fake_perf_counter )
216   Вызывает executor.schedule(callable_mock1())
217   Вызывает executor.schedule(callable_mock2())
218   Вызывает executor.schedule(callable_mock3())
221   Записывает в get_current_thread_ident_mock.return_value значение ( self._get_fake_thread_ident() )
224   Вызывает fake_unreal.tick()
225   Вызывает callable_mock1.assert_awaited_once_with()
226   Вызывает callable_mock2.assert_awaited_once_with()
228   Вызывает callable_mock3.assert_not_awaited()
```

<a id="sym-2108711"></a>

## test_create_singleton

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_editor_thread_coroutine_executor.py, строка 231 · function

```
test_create_singleton(self)
```

AST · строки 231–270

```
232 Операция — """Test creating and cleaning up the singleton."""
235 В контексте — with CustomThreadCoroutineExecutor._instance_lock
236   В контексте — with ( configure_editor_thread_ticker( main_thread_ident=self._get_current_thread_ident(), ) as _, mock.patch.object( CustomThreadCoroutineExecutor, '_instance_lock', Lock() ), mock.patch.object( CustomThreadCoroutineExecutor, '_instance_exit_stack', ExitStack() ) as _, mock.patch.object( CustomThreadCoroutineExecutor, '_instance', None ) as _, ExitStack() as wrapper_exit_stack, )
253     В контексте — with wrapper_exit_stack
254       В контексте — with closing(CustomThreadCoroutineExecutor)
255         Записывает в executor значение ( CustomThreadCoroutineExecutor.get_or_create() )
258         Записывает в executor_on_unregister_wrapper значение ( wrapper_exit_stack.enter_context( mock.patch.object( executor, '_on_unregister', # pylint: disable=protected-access side_effect=executor._on_unregister) ) )
266         Записывает в callable_mock значение mock.AsyncMock()
267         Вызывает executor.schedule(callable_mock())
268         Вызывает callable_mock.assert_awaited_once_with()
269         Вызывает executor_on_unregister_wrapper.assert_not_called()
270       Вызывает executor_on_unregister_wrapper.assert_called_once()
```

<a id="sym-2108712"></a>

## test_execute_valid_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 27 · function

```
test_execute_valid_tool(self)
```

AST · строки 27–34

```
28 Операция — """Test that executing a toolset thru registry ExecuteTool works properly."""
29 Записывает в our_msg значение 'Hi'
30 Записывает в request значение {'msg': our_msg}
31 Записывает в result значение await execute_tool( DEMO_TOOLSET_NAME, DemoPythonToolset.hello_world.__name__, request)
33 Записывает в expected_result значение f'Hello, world! {our_msg} from demo toolset'
34 Вызывает self.assertEqual(result['returnValue'], expected_result)
```

<a id="sym-2108713"></a>

## test_execute_invalid_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 36 · function

```
test_execute_invalid_tool(self)
```

AST · строки 36–44

```
37 Операция — """Test that executing an invalid tool thru registry ExecuteTool errors out properly."""
38 Записывает в request значение {'msg': 'Hi'}
39 Записывает в tool_name значение 'nonexistent_tool'
40 Записывает в expected_error_msg значение f'Unknown tool {tool_name}'
41 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
42   Записывает в _ значение await execute_tool( DEMO_TOOLSET_NAME, tool_name, request)
44 Вызывает self.assertEqual(str(context.exception), expected_error_msg)
```

<a id="sym-2108714"></a>

## test_execute_invalid_toolset

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 46 · function

```
test_execute_invalid_toolset(self)
```

AST · строки 46–56

```
47 Операция — """Test that executing an invalid toolset thru registry ExecuteTool errors out properly."""
48 Записывает в request значение {'msg': 'Hi'}
49 Записывает в invalid_toolset_name значение DEMO_TOOLSET_NAME + 'Invalid'
51 Вызывает unreal.AutomationLibrary.add_expected_plain_log_error( f'Toolset \'{invalid_toolset_name}\' not found', 1)
54 В контексте — with self.assertRaises(ToolsetIsNotRegistered)
55   Записывает в _ значение await execute_tool( invalid_toolset_name, 'nonexistent_tool', request)
```

<a id="sym-2108715"></a>

## test_execute_tool_no_output

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 58 · function

```
test_execute_tool_no_output(self)
```

AST · строки 58–65

```
59 Операция — """Test that executing a tool that returns no output behaves as expected."""
60 Обновляет request операцией : dict[str, Any] = с {}
61 Записывает в tool_name значение DemoPythonToolset.hello_void.__name__
63 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, tool_name, request)
64 Записывает в expected_result значение None
65 Вызывает self.assertEqual(result['returnValue'], expected_result)
```

<a id="sym-2108716"></a>

## test_execute_tool_simple_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 67 · function

```
test_execute_tool_simple_params(self)
```

AST · строки 67–73

```
68 Операция — """Test that invoking tool method works as expected with basic param types."""
69 Записывает в our_msg значение 'Hi'
70 Записывает в request значение {'msg': our_msg}
71 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_world', request)
72 Записывает в expected_result значение f'Hello, world! {our_msg} from demo toolset'
73 Вызывает self.assertEqual(result['returnValue'], expected_result)
```

<a id="sym-2108717"></a>

## test_execute_tool_optional_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 75 · function

```
test_execute_tool_optional_params(self)
```

AST · строки 75–91

```
76 Операция — """Test that invoking tool method works as expected with optional params."""
78 Обновляет request операцией : dict[str, Any] = с {}
79 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_optional', request)
80 Записывает в expected_result значение None
81 Вызывает self.assertEqual(result['returnValue'], expected_result)
83 Записывает в request значение {'input': None}
84 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_optional', request)
85 Записывает в expected_result значение None
86 Вызывает self.assertEqual(result['returnValue'], expected_result)
88 Записывает в request значение {'input': 14}
89 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_optional', request)
90 Записывает в expected_result значение 14
91 Вызывает self.assertEqual(result['returnValue'], expected_result)
```

<a id="sym-2108718"></a>

## test_execute_tool_struct_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 93 · function

```
test_execute_tool_struct_params(self)
```

AST · строки 93–99

```
94 Операция — """Test that invoking tool method works as expected with struct param types."""
95 Обновляет request операцией : dict[str, Any] = с {'test_input': {'value_1': 'foo', 'value_2': 42}}
96 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_struct', request)
97 Записывает в expected_result значение {'success': True, 'a_number': 42.0, 'many_results': ['a', 'b', 'c']}
99 Вызывает self.assertDictEqual(result['returnValue'], expected_result)
```

<a id="sym-2108719"></a>

## test_execute_tool_object_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 101 · function

```
test_execute_tool_object_params(self)
```

AST · строки 101–107

```
102 Операция — """Test that invoking tool method works as expected with object param types."""
103 Записывает в test_object значение ToolsetTestObject()
104 Обновляет request операцией : dict[str, Any] = с {'input': { 'refPath' : test_object.get_path_name() } }
105 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_object', request)
106 Записывает в expected_result значение { 'refPath' : test_object.get_path_name() }
107 Вызывает self.assertDictEqual(result['returnValue'], expected_result)
```

<a id="sym-2108720"></a>

## test_execute_tool_list_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 109 · function

```
test_execute_tool_list_params(self)
```

AST · строки 109–114

```
110 Операция — """Test that invoking tool method works as expected with list param types."""
111 Записывает в request значение {'input': ['foo', 'bar']}
112 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_list', request)
113 Записывает в expected_result значение ['foo', 'bar']
114 Вызывает self.assertEqual(result['returnValue'], expected_result)
```

<a id="sym-2108721"></a>

## test_execute_tool_dict_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 116 · function

```
test_execute_tool_dict_params(self)
```

AST · строки 116–122

```
117 Операция — """Test that invoking tool method works as expected with dict param types."""
118 Записывает в contents значение {'foo': 3.0, 'bar': 42.0}
119 Записывает в request значение {'input': contents}
120 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_dict', request)
121 Записывает в expected_result значение contents
122 Вызывает self.assertDictEqual(result['returnValue'], expected_result)
```

<a id="sym-2108722"></a>

## test_execute_tool_set_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 124 · function

```
test_execute_tool_set_params(self)
```

AST · строки 124–130

```
125 Операция — """Test that invoking tool method works as expected with set param types."""
126 Записывает в contents значение [1.0, 9.0]
127 Записывает в request значение {'input': contents}
128 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_set', request)
129 Записывает в expected_result значение contents
130 Вызывает self.assertEqual(result['returnValue'], expected_result)
```

<a id="sym-2108723"></a>

## test_execute_tool_handle_call_that_returns_failure

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 132 · function

```
test_execute_tool_handle_call_that_returns_failure(self)
```

AST · строки 132–139

```
133 Операция — """Test that invoking a tool method that returns a failed result is handled properly."""
134 Обновляет request операцией : dict[str, Any] = с { 'test_input': {'value_1': 'fail', 'value_2': 0.0} }
137 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_struct', request)
138 Записывает в expected_result значение {'success': False, 'a_number': -1.0, 'many_results': []}
139 Вызывает self.assertDictEqual(result['returnValue'], expected_result)
```

<a id="sym-2108724"></a>

## test_execute_tool_handle_error

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 141 · function

```
test_execute_tool_handle_error(self)
```

AST · строки 141–150

```
142 Операция — """Test that invoking a tool method that generates an error on call is handled properly."""
143 Обновляет request операцией : dict[str, Any] = с { 'test_input': {'value_1': 'fail', 'value_2': 0.0} }
146 Записывает в tool_name значение 'hello_struct_nonexistent'
147 Записывает в expected_error_msg значение f'Unknown tool {tool_name}'
148 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
149   Записывает в _ значение await execute_tool(DEMO_TOOLSET_NAME, tool_name, request)
150 Вызывает self.assertEqual(str(context.exception), expected_error_msg)
```

<a id="sym-2108725"></a>

## test_execute_tool_default_params_provided

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 152 · function

```
test_execute_tool_default_params_provided(self)
```

AST · строки 152–160

```
153 Операция — """Test that invoking tool with default param types works when provided."""
154 Записывает в world_count значение 3
155 Обновляет request операцией : dict[str, Any] = с { 'msg': 'Guten Tag', "world_count": world_count }
158 Записывает в result значение await execute_tool(DEMO_TOOLSET_NAME, 'hello_many_worlds', request)
159 Записывает в expected_result значение world_count
160 Вызывает self.assertEqual(result['returnValue'], expected_result)
```

<a id="sym-2108726"></a>

## test_execute_tool_raises_error

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 168 · function

```
test_execute_tool_raises_error(self)
```

AST · строки 168–178

```
169 Операция — """Test that invoking tool that raises error propagates error properly."""
172 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
173   Операция — await execute_tool( ERROR_PRONE_TOOLSET_NAME, 'bad_tool', {"msg": "Guten Tag"})
178 Вызывает self.assertEqual('Bad tool bad', str(context.exception))
```

<a id="sym-2108727"></a>

## test_execute_tool_catches_scripting_exceptions

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 180 · function

```
test_execute_tool_catches_scripting_exceptions(self)
```

AST · строки 180–195

```
181 Операция — """Test that scripting layer exceptions are captured as errors properly."""
187 В контексте — with self.assertRaises(RuntimeError) as context
188   Операция — await execute_tool( ERROR_PRONE_TOOLSET_NAME, 'bad_typed_tool', {"msg": "hello"})
193 Вызывает self.assertIn( 'NativizeProperty: Cannot nativize \'NoneType\' as \'ReturnValue\'', str(context.exception))
```

<a id="sym-2108728"></a>

## test_null_object_param

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 197 · function

```
test_null_object_param(self)
```

AST · строки 197–203

```
198 Операция — """Ensure passing null object param raises error."""
199 Записывает в tool_name значение 'takes_uobject'
200 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
201   Операция — await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': ''}})
203 Вызывает self.assertIn('None is not valid', str(context.exception))
```

<a id="sym-2108729"></a>

## test_null_class_param

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 205 · function

```
test_null_class_param(self)
```

AST · строки 205–211

```
206 Операция — """Ensure passing null class param raises error."""
207 Записывает в tool_name значение 'takes_uclass'
208 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
209   Операция — await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': ''}})
211 Вызывает self.assertIn('None is not valid', str(context.exception))
```

<a id="sym-2108730"></a>

## test_convert_optional_object_param

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 213 · function

```
test_convert_optional_object_param(self)
```

AST · строки 213–218

```
214 Операция — """Test passing None to optional object param does not raise error."""
215 Записывает в tool_name значение 'takes_optional_uobject'
216 Записывает в result значение await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': ''}})
218 Вызывает self.assertEqual(result['returnValue'], None)
```

<a id="sym-2108731"></a>

## test_param_actor_as_uobject

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 220 · function

```
test_param_actor_as_uobject(self)
```

AST · строки 220–227

```
221 Операция — """Ensure passing actor as uobject param does not error."""
222 Записывает в tool_name значение 'takes_uobject'
223 Записывает в test_actor значение ToolsetTestActor()
224 Записывает в result значение await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': test_actor.get_path_name()}})
227 Вызывает self.assertEqual(result['returnValue'], None)
```

<a id="sym-2108732"></a>

## test_param_actor_as_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 229 · function

```
test_param_actor_as_class(self)
```

AST · строки 229–237

```
230 Операция — """Ensure passing actor as uclass param raises error."""
231 Записывает в tool_name значение 'takes_uclass'
232 Записывает в test_actor значение ToolsetTestActor()
233 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
234   Операция — await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': test_actor.get_path_name()}})
237 Вызывает self.assertIn('is not valid', str(context.exception))
```

<a id="sym-2108733"></a>

## test_param_object_as_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 239 · function

```
test_param_object_as_class(self)
```

AST · строки 239–247

```
240 Операция — """Ensure passing uobject as uclass param raises error."""
241 Записывает в tool_name значение 'takes_uclass'
242 Записывает в test_object значение ToolsetTestObject()
243 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
244   Операция — await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': test_object.get_path_name()}})
247 Вызывает self.assertIn('is not valid', str(context.exception))
```

<a id="sym-2108734"></a>

## test_param_actor_as_actor

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 249 · function

```
test_param_actor_as_actor(self)
```

AST · строки 249–256

```
250 Операция — """Ensure passing actor as actor param does not error."""
251 Записывает в tool_name значение 'takes_actor'
252 Записывает в test_actor значение ToolsetTestActor()
253 Записывает в result значение await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': test_actor.get_path_name()}})
256 Вызывает self.assertEqual(result['returnValue'], None)
```

<a id="sym-2108735"></a>

## test_param_object_as_actor

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 258 · function

```
test_param_object_as_actor(self)
```

AST · строки 258–266

```
259 Операция — """Ensure passing uobject as actor param raises error."""
260 Записывает в tool_name значение 'takes_actor'
261 Записывает в test_object значение ToolsetTestObject()
262 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
263   Операция — await execute_tool( ERROR_PRONE_TOOLSET_NAME, tool_name, {'obj': {'refPath': test_object.get_path_name()}})
266 Вызывает self.assertIn('is not valid', str(context.exception))
```

<a id="sym-2108736"></a>

## setUpClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 278 · function

```
setUpClass(cls)
```

AST · строки 278–279

```
279 Вызывает unreal.ToolsetRegistry.register_toolset_class(unreal.FakeErrorProneToolset)
```

<a id="sym-2108737"></a>

## tearDownClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 282 · function

```
tearDownClass(cls)
```

AST · строки 282–283

```
283 Вызывает unreal.ToolsetRegistry.unregister_toolset_class(unreal.FakeErrorProneToolset)
```

<a id="sym-2108738"></a>

## test_failure_is_catchable_from_execute_tool_sync

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_execute_tool.py, строка 285 · function

```
test_failure_is_catchable_from_execute_tool_sync(self)
```

AST · строки 285–289

```
286 Операция — """execute_tool surfaces the C++ failure as ToolsetToolInvocationError."""
287 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
288   Операция — await execute_tool(FAKE_ERROR_PRONE_TOOLSET_NAME, BUGGY_TOOL_NAME, {})
289 Вызывает self.assertIn(BUGGY_TOOL_ERROR_MESSAGE, str(context.exception))
```

<a id="sym-2108739"></a>

## setUp

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registration.py, строка 24 · function

```
setUp(self)
```

AST · строки 24–35

```
25 Записывает в exit_stack значение ExitStack()
26 Вызывает self.addCleanup(exit_stack.close)
28 Обновляет self._mock_toolsets операцией : list[type] = с [MockToolset1, MockToolset2]
29 Записывает в _ значение exit_stack.enter_context(FakeToolsetRegistry.install())
30 Записывает в _ значение exit_stack.enter_context( mock.patch.object( Registration, '_registry', new_callable=lambda *unused_args: FakeToolsetRegistry ) )
```

<a id="sym-2108740"></a>

## create_registration

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registration.py, строка 37 · function

```
Registration create_registration(self)
```

AST · строки 37–39

```
38 Операция — """Create registration instance with mock toolsets."""
39 Возвращает Registration(self._mock_toolsets)
```

<a id="sym-2108741"></a>

## test_register_not_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registration.py, строка 41 · function

```
test_register_not_available(self)
```

AST · строки 41–48

```
42 Операция — """Test registration when the toolset registry isn't available."""
43 Записывает в FakeToolsetRegistry.available значение False
44 Записывает в registration значение self.create_registration()
45 Вызывает self.assertFalse(registration.register())
46 Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), [] )
```

<a id="sym-2108742"></a>

## test_unregister_not_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registration.py, строка 50 · function

```
test_unregister_not_available(self)
```

AST · строки 50–57

```
51 Операция — """Test unregistration when the toolset registry isn't available."""
52 Записывает в FakeToolsetRegistry.available значение False
53 Записывает в registration значение self.create_registration()
54 Вызывает registration.unregister()
55 Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), [] )
```

<a id="sym-2108743"></a>

## test_register_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registration.py, строка 59 · function

```
test_register_available(self)
```

AST · строки 59–66

```
60 Операция — """Test registration when the toolset registry is available."""
61 Записывает в registration значение self.create_registration()
62 Вызывает self.assertTrue(registration.register())
63 Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), self._mock_toolsets )
```

<a id="sym-2108744"></a>

## test_unregister_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registration.py, строка 68 · function

```
test_unregister_available(self)
```

AST · строки 68–75

```
69 Операция — """Test unregistration when the toolset registry is available."""
70 Записывает в registration значение self.create_registration()
71 Вызывает registration.register()
72 Вызывает registration.unregister()
73 Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), [] )
```

<a id="sym-2108745"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 28 · function

```
__init__(self)
```

AST · строки 28–32

```
29 Операция — """Initialize a pending result."""
30 Записывает в self._complete значение False
31 Обновляет self._value операцией : str = с ''
32 Обновляет self._error операцией : str = с ''
```

<a id="sym-2108746"></a>

## is_complete

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 35 · function

```
bool is_complete(self)
```

AST · строки 35–37

```
36 Операция — """Whether the result is complete."""
37 Возвращает self._complete
```

<a id="sym-2108747"></a>

## value

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 40 · function

```
Any value(self)
```

AST · строки 40–42

```
41 Операция — """Value of the result when complete."""
42 Возвращает self._value
```

<a id="sym-2108748"></a>

## error

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 45 · function

```
Any error(self)
```

AST · строки 45–47

```
46 Операция — """Error message if complete and the call failed."""
47 Возвращает self._error
```

<a id="sym-2108749"></a>

## set_result

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 49 · function

```
None set_result(self, value: str)
```

AST · строки 49–57

```
50 Операция — """Complete the result with a value.

    Args:
        value: Value to assign.
    """
55 Операция — assert not self.is_complete
56 Записывает в self._value значение value
57 Записывает в self._complete значение True
```

<a id="sym-2108750"></a>

## set_error

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 59 · function

```
None set_error(self, error: str)
```

AST · строки 59–67

```
60 Операция — """Complete the result with an error.

    Args:
        error: Error to assign.
    """
65 Операция — assert not self.is_complete
66 Записывает в self._error значение error
67 Записывает в self._complete значение True
```

<a id="sym-2108751"></a>

## is_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 77 · function

```
bool is_available(cls)
```

AST · строки 77–79

```
78 Операция — """Whether the registry is available."""
79 Возвращает cls.available
```

<a id="sym-2108752"></a>

## is_toolset_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 82 · function

```
bool is_toolset_registered(cls, toolset_name: str)
```

AST · строки 82–84

```
83 Операция — """Whether a toolset is registered."""
84 Возвращает cls.find_toolset_class(toolset_name) is not None
```

<a id="sym-2108753"></a>

## is_toolset_class_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 87 · function

```
bool is_toolset_class_registered(cls, toolset_class: type)
```

AST · строки 87–89

```
88 Операция — """Whether a toolset class is registered."""
89 Возвращает toolset_class in cls._toolset_classes_by_name.values()
```

<a id="sym-2108754"></a>

## register_toolset_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 92 · function

```
None register_toolset_class(cls, toolset_class: type)
```

AST · строки 92–94

```
93 Операция — """Register a toolset."""
94 Записывает в cls._toolset_classes_by_name[toolset_class.__name__] значение toolset_class
```

<a id="sym-2108755"></a>

## unregister_toolset_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 97 · function

```
None unregister_toolset_class(cls, toolset_class: type)
```

AST · строки 97–99

```
98 Операция — """Unregister a toolset."""
99 Операция — del cls._toolset_classes_by_name[toolset_class.__name__]
```

<a id="sym-2108756"></a>

## execute_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 102 · function

```
ToolCallAsyncResultProtocol execute_tool( cls, toolset_name: str, tool_name: str, json_input: str )
```

AST · строки 102–118

```
105 Операция — """Execute a tool."""
106 Записывает в toolset значение cls.find_toolset_class(toolset_name)
107 Если not toolset
108   Записывает в result значение FakeToolCallAsyncResult()
109   Вызывает result.set_error(f'{toolset_name}.{tool_name} not registered ')
110   Возвращает result
112 Записывает в tool значение getattr(toolset, tool_name, None)
113 Если not callable(tool)
114   Записывает в result значение FakeToolCallAsyncResult()
115   Вызывает result.set_error(f'{toolset_name}.{tool_name} not found: {tool}')
116   Возвращает result
118 Возвращает tool(json_input)
```

<a id="sym-2108757"></a>

## reset

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 121 · function

```
None reset(cls)
```

AST · строки 121–124

```
122 Операция — """Reset the fake to its initial state."""
123 Записывает в cls.available значение True
124 Вызывает cls._toolset_classes_by_name.clear()
```

<a id="sym-2108758"></a>

## get_registered_toolset_classes

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 127 · function

```
FrozenSet[type] get_registered_toolset_classes(cls)
```

AST · строки 127–133

```
128 Операция — """Get registered toolset clasess.

    Returns:
        Toolset classes registered with the fake.
    """
133 Возвращает frozenset(cls._toolset_classes_by_name.values())
```

<a id="sym-2108759"></a>

## install

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 137 · function

```
Generator[ToolsetRegistryProtocol,None,None] install(cls)
```

AST · строки 137–150

```
138 Операция — """Install the fake toolset registry.

    Yields:
        This class.
    """
143 Вызывает cls.reset()
144 В контексте — with mock.patch.object( _registry_interface, 'get_toolset_registry', cls )
147   Защищённый блок — try
148     Передаёт управление итератору — yield cls
149   finally
150     Вызывает cls.reset()
```

<a id="sym-2108760"></a>

## spy_on_unregister_toolset_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 154 · function

```
(Generator[mock.Mock,None,None]) spy_on_unregister_toolset_class(cls)
```

AST · строки 154–166

```
157 Операция — """Hook unregister toolset class with a mock.

    Yields:
        Mock that reports calls to unregister_toolset_class.
    """
162 В контексте — with mock.patch.object( cls, 'unregister_toolset_class', side_effect=cls.unregister_toolset_class ) as mock_unregister_toolset_class
166   Передаёт управление итератору — yield mock_unregister_toolset_class
```

<a id="sym-2108761"></a>

## find_toolset_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 169 · function

```
type|None find_toolset_class(cls, toolset_name: str)
```

AST · строки 169–178

```
170 Операция — """Find a toolset class by name.

    Args:
        toolset_name: Toolset name to find.

    Returns:
        Toolset class if found None otherwise.
    """
178 Возвращает cls._toolset_classes_by_name.get(toolset_name)
```

<a id="sym-2108762"></a>

## setUp

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 189 · function

```
setUp(self)
```

AST · строки 189–192

```
190 Операция — """Install the fake toolset registry."""
191 Записывает в self._exit_stack значение ExitStack()
192 Записывает в _ значение self._exit_stack.enter_context(FakeToolsetRegistry.install())
```

<a id="sym-2108763"></a>

## tearDown

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 194 · function

```
tearDown(self)
```

AST · строки 194–196

```
195 Операция — """Uninstall fakes."""
196 Вызывает self._exit_stack.close()
```

<a id="sym-2108764"></a>

## test_find_toolset_classes

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 202 · function

```
test_find_toolset_classes(self)
```

AST · строки 202–206

```
203 Операция — """Test finding toolset classes in a module.."""
204 Вызывает self.assertCountEqual( find_toolset_classes([demo_toolset]), self._TOOLSET_CLASSES )
```

<a id="sym-2108765"></a>

## test_not_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 212 · function

```
test_not_available(self)
```

AST · строки 212–220

```
213 Операция — """Test registration when the registry is not available."""
214 Записывает в FakeToolsetRegistry.available значение False
215 Вызывает self.assertSequenceEqual( register_toolset_classes(self._TOOLSET_CLASSES), [] )
218 Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), [] )
```

<a id="sym-2108766"></a>

## test_not_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 222 · function

```
test_not_registered(self)
```

AST · строки 222–230

```
223 Операция — """Test registration when toolsets are not registered."""
224 Вызывает self.assertSequenceEqual( register_toolset_classes(self._TOOLSET_CLASSES), [] )
227 Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), self._TOOLSET_CLASSES )
```

<a id="sym-2108767"></a>

## test_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 232 · function

```
test_registered(self)
```

AST · строки 232–253

```
233 Операция — """Test registering toolsets when they're already registered."""
234 В контексте — with FakeToolsetRegistry.spy_on_unregister_toolset_class() as ( mock_unregister_toolset_class )
237   Вызывает self.assertSequenceEqual( register_toolset_classes(self._TOOLSET_CLASSES), [] )
240   Вызывает self.assertSequenceEqual( register_toolset_classes(self._TOOLSET_CLASSES), [] )
243   Вызывает mock_unregister_toolset_class.assert_has_calls( [ mock.call(toolset_class) for toolset_class in self._TOOLSET_CLASSES ], any_order=True )
250   Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), self._TOOLSET_CLASSES )
```

<a id="sym-2108768"></a>

## test_not_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 259 · function

```
test_not_available(self)
```

AST · строки 259–268

```
260 Операция — """Test unregistration when the registry is not available."""
261 Записывает в FakeToolsetRegistry.available значение False
262 В контексте — with FakeToolsetRegistry.spy_on_unregister_toolset_class() as ( mock_unregister_toolset_class )
265   Вызывает self.assertSequenceEqual( unregister_toolset_classes(self._TOOLSET_CLASSES), [] )
268   Вызывает mock_unregister_toolset_class.assert_not_called()
```

<a id="sym-2108769"></a>

## test_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 270 · function

```
test_registered(self)
```

AST · строки 270–279

```
271 Операция — """Test unregistration when toolsets are registered."""
272 Вызывает register_toolset_classes(self._TOOLSET_CLASSES)
273 Вызывает self.assertCountEqual( unregister_toolset_classes(self._TOOLSET_CLASSES), self._TOOLSET_CLASSES )
277 Вызывает self.assertCountEqual( FakeToolsetRegistry.get_registered_toolset_classes(), [] )
```

<a id="sym-2108770"></a>

## test_registered_not_registered

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 281 · function

```
test_registered_not_registered(self)
```

AST · строки 281–289

```
282 Операция — """Test unregistration when toolsets are registered."""
283 В контексте — with FakeToolsetRegistry.spy_on_unregister_toolset_class() as ( mock_unregister_toolset_class )
286   Вызывает self.assertSequenceEqual( unregister_toolset_classes(self._TOOLSET_CLASSES), [] )
289   Вызывает mock_unregister_toolset_class.assert_not_called()
```

<a id="sym-2108771"></a>

## success

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 296 · function

```
ToolCallAsyncResultProtocol success(cls, json_input: str)
```

AST · строки 296–307

```
297 Операция — """Succesful tool that returns the provided input.

    Args:
        json_input: What to return.

    Returns:
        Result with the provided input.
    """
305 Записывает в result значение FakeToolCallAsyncResult()
306 Вызывает result.set_result(json_input)
307 Возвращает result
```

<a id="sym-2108772"></a>

## failure

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 310 · function

```
ToolCallAsyncResultProtocol failure(cls, json_input: str)
```

AST · строки 310–322

```
311 Операция — """Tool that fails.

    Args:
        json_input: Ignored.

    Returns:
        An error.
    """
319 Записывает в _ значение json_input
320 Записывает в result значение FakeToolCallAsyncResult()
321 Вызывает result.set_error('failed')
322 Возвращает result
```

<a id="sym-2108773"></a>

## invalid_result

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 325 · function

```
ToolCallAsyncResultProtocol invalid_result(cls, json_input: str)
```

AST · строки 325–337

```
326 Операция — """Tool that doesn't return a valid result type.

    Args:
        json_input: Ignored.

    Returns:
        Invalid object.
    """
334 Записывает в _ значение json_input
335 Записывает в result значение FakeToolCallAsyncResult()
336 Вызывает result.set_result('invalid_json_output')
337 Возвращает result
```

<a id="sym-2108774"></a>

## invalid_result_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 340 · function

```
ToolCallAsyncResultProtocol invalid_result_type(cls, json_input: str)
```

AST · строки 340–350

```
341 Операция — """Tool that doesn't return a valid result type.

    Args:
        json_input: Ignored.

    Returns:
        Invalid object.
    """
349 Записывает в _ значение json_input
350 Возвращает {}
```

<a id="sym-2108775"></a>

## setUp

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 356 · function

```
setUp(self)
```

AST · строки 356–359

```
357 Операция — """Register the fake tool with the registry."""
358 Вызывает super().setUp()
359 Вызывает FakeToolsetRegistry.register_toolset_class(FakeTool)
```

<a id="sym-2108776"></a>

## test_success

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 361 · function

```
test_success(self)
```

AST · строки 361–367

```
362 Операция — """Test successfully executing a tool."""
363 Записывает в tool_input значение {'hay': 'barn'}
364 Записывает в result значение await execute_tool( FakeTool.__name__, FakeTool.success.__name__, tool_input )
367 Вызывает self.assertDictEqual(result, tool_input)
```

<a id="sym-2108777"></a>

## test_failure

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 369 · function

```
test_failure(self)
```

AST · строки 369–374

```
370 Операция — """Test executing a failing tool."""
371 В контексте — with self.assertRaises(ToolsetToolInvocationError)
372   Записывает в _ значение await execute_tool( FakeTool.__name__, FakeTool.failure.__name__, {} )
```

<a id="sym-2108778"></a>

## test_invalid_result

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 376 · function

```
test_invalid_result(self)
```

AST · строки 376–381

```
377 Операция — """Test executing a tool that completes with invalid output."""
378 В контексте — with self.assertRaises(ToolsetToolInvocationError)
379   Записывает в _ значение await execute_tool( FakeTool.__name__, FakeTool.invalid_result.__name__, {} )
```

<a id="sym-2108779"></a>

## test_invalid_result_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 383 · function

```
test_invalid_result_type(self)
```

AST · строки 383–388

```
384 Операция — """Test executing a tool that returns an invalid result."""
385 В контексте — with self.assertRaises(ToolsetToolInvocationNoOutput)
386   Записывает в _ значение await execute_tool( FakeTool.__name__, FakeTool.invalid_result_type.__name__, {} )
```

<a id="sym-2108780"></a>

## test_missing_toolset

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 390 · function

```
test_missing_toolset(self)
```

AST · строки 390–395

```
391 Операция — """Test executing a toolset that is missing."""
392 В контексте — with self.assertRaises(ToolsetIsNotRegistered)
393   Записывает в _ значение await execute_tool( 'FakeyTool', FakeTool.success.__name__, {} )
```

<a id="sym-2108781"></a>

## test_missing_tool

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_registry_interface.py, строка 397 · function

```
test_missing_tool(self)
```

AST · строки 397–400

```
398 Операция — """Test executing a missing tool."""
399 В контексте — with self.assertRaises(ToolsetIsNotRegistered)
400   Записывает в _ значение await execute_tool(FakeTool.__name__, 'wibble', {})
```

<a id="sym-2108782"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 29 · function

```
__init__( self, test: unittest.TestCase, nodes: list[str], command_output: str, connection_error: Exception | None, command_error: Exception | None)
```

AST · строки 29–42

```
35 Записывает в self._test значение test
36 Записывает в self._nodes значение nodes
37 Записывает в self._command_output значение command_output
38 Записывает в self._connection_error значение connection_error
39 Записывает в self._command_error значение command_error
40 Записывает в self._state значение RemoteState.STOPPED
41 Записывает в self.last_command значение None
42 Записывает в self.last_exec_mode значение None
```

<a id="sym-2108783"></a>

## remote_nodes

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 45 · function

```
remote_nodes(self)
```

AST · строки 45–46

```
46 Возвращает self._nodes
```

<a id="sym-2108784"></a>

## stopped

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 49 · function

```
stopped(self)
```

AST · строки 49–50

```
50 Возвращает self._state == RemoteState.STOPPED
```

<a id="sym-2108785"></a>

## closed

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 53 · function

```
closed(self)
```

AST · строки 53–54

```
54 Возвращает self._state != RemoteState.OPENED
```

<a id="sym-2108786"></a>

## start

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 56 · function

```
start(self)
```

AST · строки 56–58

```
57 Вызывает self._test.assertEqual(self._state, RemoteState.STOPPED)
58 Записывает в self._state значение RemoteState.STARTED
```

<a id="sym-2108787"></a>

## stop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 60 · function

```
stop(self)
```

AST · строки 60–62

```
61 Вызывает self._test.assertEqual(self._state, RemoteState.STARTED)
62 Записывает в self._state значение RemoteState.STOPPED
```

<a id="sym-2108788"></a>

## open_command_connection

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 64 · function

```
open_command_connection(self, node_id)
```

AST · строки 64–68

```
65 Вызывает self._test.assertEqual(self._state, RemoteState.STARTED)
66 Если self._connection_error is not None
67   Выбрасывает исключение — raise self._connection_error
68 Записывает в self._state значение RemoteState.OPENED
```

<a id="sym-2108789"></a>

## close_command_connection

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 70 · function

```
close_command_connection(self)
```

AST · строки 70–72

```
71 Вызывает self._test.assertEqual(self._state, RemoteState.OPENED)
72 Записывает в self._state значение RemoteState.STARTED
```

<a id="sym-2108790"></a>

## run_command

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 74 · function

```
run_command(self, command, exec_mode)
```

AST · строки 74–80

```
75 Вызывает self._test.assertEqual(self._state, RemoteState.OPENED)
76 Если self._command_error is not None
77   Выбрасывает исключение — raise self._command_error
78 Записывает в self.last_command значение command
79 Записывает в self.last_exec_mode значение exec_mode
80 Возвращает {'output': [{'type': 'Info', 'output': self._command_output}]}
```

<a id="sym-2108791"></a>

## create

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 84 · function

```
create( cls, test: unittest.TestCase, nodes = (_NODE,), command_output: str = '', connection_error: Exception | None = None, command_error: Exception | None = None)
```

AST · строки 84–100

```
90 Записывает в instance значение cls(test, nodes, command_output, connection_error, command_error)
91 Вызывает cls.instances.append(instance)
92 Защищённый блок — try
93   Передаёт управление итератору — yield ( types.SimpleNamespace( RemoteExecution=lambda: instance, MODE_EXEC_FILE='ExecuteFile'), cls.instances )
99 finally
100   Записывает в cls.instances значение []
```

<a id="sym-2108792"></a>

## test_success_returns_zero

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 105 · function

```
test_success_returns_zero(self)
```

AST · строки 105–107

```
106 В контексте — with FakeRemoteExecution.create(self) as (fake, _)
107   Вызывает self.assertEqual(_run_remote_with(fake, 'toolset_registry'), 0)
```

<a id="sym-2108793"></a>

## test_stop_called_on_success

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 109 · function

```
test_stop_called_on_success(self)
```

AST · строки 109–112

```
110 В контексте — with FakeRemoteExecution.create(self) as (fake, instances)
111   Вызывает _run_remote_with(fake, 'toolset_registry')
112   Вызывает self.assertTrue(instances[0].stopped)
```

<a id="sym-2108794"></a>

## test_close_connection_called_on_success

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 114 · function

```
test_close_connection_called_on_success(self)
```

AST · строки 114–117

```
115 В контексте — with FakeRemoteExecution.create(self) as (fake, instances)
116   Вызывает _run_remote_with(fake, 'toolset_registry')
117   Вызывает self.assertTrue(instances[0].closed)
```

<a id="sym-2108795"></a>

## test_timeout_returns_one

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 119 · function

```
test_timeout_returns_one(self)
```

AST · строки 119–122

```
120 Операция — """No nodes within timeout → returns 1."""
121 В контексте — with FakeRemoteExecution.create(self, nodes=[]) as (fake, _)
122   Вызывает self.assertEqual(_run_remote_with(fake, 'toolset_registry', timeout=0), 1)
```

<a id="sym-2108796"></a>

## test_timeout_calls_stop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 124 · function

```
test_timeout_calls_stop(self)
```

AST · строки 124–128

```
125 Операция — """stop() is called even when a timeout occurs."""
126 В контексте — with FakeRemoteExecution.create(self, nodes=[]) as (fake, instances)
127   Вызывает _run_remote_with(fake, 'toolset_registry', timeout=0)
128   Вызывает self.assertTrue(instances[0].stopped)
```

<a id="sym-2108797"></a>

## test_connection_error_returns_one

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 130 · function

```
test_connection_error_returns_one(self)
```

AST · строки 130–139

```
131 Операция — """open_command_connection raising → state stays STARTED, not OPENED."""
132 В контексте — with FakeRemoteExecution.create( self, connection_error=RuntimeError('connection refused') ) as (_, instances)
135   Записывает в instance значение instances[0]
136   Вызывает instance.start()
137   В контексте — with self.assertRaises(RuntimeError)
138     Вызывает instance.open_command_connection(_NODE['node_id'])
139   Вызывает self.assertFalse(instance.stopped)
```

<a id="sym-2108798"></a>

## test_connection_error_calls_stop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 141 · function

```
test_connection_error_calls_stop(self)
```

AST · строки 141–151

```
142 Операция — """stop() is callable after open_command_connection raises."""
143 В контексте — with FakeRemoteExecution.create( self, connection_error=RuntimeError('connection refused') ) as (_, instances)
146   Записывает в instance значение instances[0]
147   Вызывает instance.start()
148   В контексте — with self.assertRaises(RuntimeError)
149     Вызывает instance.open_command_connection(_NODE['node_id'])
150   Вызывает instance.stop()
151   Вызывает self.assertTrue(instance.stopped)
```

<a id="sym-2108799"></a>

## test_command_error_returns_one

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 153 · function

```
test_command_error_returns_one(self)
```

AST · строки 153–158

```
154 Операция — """run_command raising → returns 1."""
155 В контексте — with FakeRemoteExecution.create( self, command_error=RuntimeError('command failed') ) as (fake, _)
158   Вызывает self.assertEqual(_run_remote_with(fake, 'toolset_registry'), 1)
```

<a id="sym-2108800"></a>

## test_command_error_calls_stop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 160 · function

```
test_command_error_calls_stop(self)
```

AST · строки 160–166

```
161 Операция — """stop() is still called when run_command raises."""
162 В контексте — with FakeRemoteExecution.create( self, command_error=RuntimeError('command failed') ) as (fake, instances)
165   Вызывает _run_remote_with(fake, 'toolset_registry')
166   Вызывает self.assertTrue(instances[0].stopped)
```

<a id="sym-2108801"></a>

## test_exec_mode_is_exec_file

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 168 · function

```
test_exec_mode_is_exec_file(self)
```

AST · строки 168–172

```
169 Операция — """run_command is called with MODE_EXEC_FILE."""
170 В контексте — with FakeRemoteExecution.create(self) as (fake, instances)
171   Вызывает _run_remote_with(fake, 'toolset_registry')
172   Вызывает self.assertEqual(instances[0].last_exec_mode, 'ExecuteFile')
```

<a id="sym-2108802"></a>

## test_command_calls_reload_on_given_package

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_reload_remote.py, строка 174 · function

```
test_command_calls_reload_on_given_package(self)
```

AST · строки 174–180

```
175 Операция — """Command imports the package and calls toolset_registry.reload_module() on it."""
176 В контексте — with FakeRemoteExecution.create(self) as (fake, instances)
177   Вызывает _run_remote_with(fake, 'animation_toolset')
178   Вызывает self.assertIn('import animation_toolset', instances[0].last_command)
179   Вызывает self.assertIn('import toolset_registry', instances[0].last_command)
180   Вызывает self.assertIn('toolset_registry.reload_module(animation_toolset)', instances[0].last_command)
```

<a id="sym-2108803"></a>

## test_python_to_unreal_type_none

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 15 · function

```
test_python_to_unreal_type_none(self)
```

AST · строки 15–17

```
16 Операция — """Test that _python_to_unreal_type returns correct type for None."""
17 Вызывает self.assertEqual(_python_to_unreal_type(None), None)
```

<a id="sym-2108804"></a>

## test_python_to_unreal_type_basic

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 19 · function

```
test_python_to_unreal_type_basic(self)
```

AST · строки 19–24

```
20 Операция — """Test that _python_to_unreal_type returns correct type for basic types."""
21 Вызывает self.assertEqual(_python_to_unreal_type(int), int)
22 Вызывает self.assertEqual(_python_to_unreal_type(str), str)
23 Вызывает self.assertEqual(_python_to_unreal_type(float), float)
24 Вызывает self.assertEqual(_python_to_unreal_type(bool), bool)
```

<a id="sym-2108805"></a>

## test_python_to_unreal_type_list

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 26 · function

```
test_python_to_unreal_type_list(self)
```

AST · строки 26–29

```
27 Операция — """Test that _python_to_unreal_type converts lists to unreal.Array."""
28 Вызывает self.assertEqual(_python_to_unreal_type(list[int]), unreal.Array(int))
29 Вызывает self.assertEqual(_python_to_unreal_type(list[str]), unreal.Array(str))
```

<a id="sym-2108806"></a>

## test_python_to_unreal_type_list_no_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 31 · function

```
test_python_to_unreal_type_list_no_type(self)
```

AST · строки 31–34

```
32 Операция — """Test _python_to_unreal_type on lists without contained type. """
33 В контексте — with self.assertRaises(ToolCallMissingAnnotation)
34   Записывает в _ значение _python_to_unreal_type(list)
```

<a id="sym-2108807"></a>

## test_python_to_unreal_type_set

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 36 · function

```
test_python_to_unreal_type_set(self)
```

AST · строки 36–39

```
37 Операция — """Test that _python_to_unreal_type converts sets to unreal.Set."""
38 Вызывает self.assertEqual(_python_to_unreal_type(set[int]), unreal.Set(int))
39 Вызывает self.assertEqual(_python_to_unreal_type(set[str]), unreal.Set(str))
```

<a id="sym-2108808"></a>

## test_python_to_unreal_type_set_no_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 41 · function

```
test_python_to_unreal_type_set_no_type(self)
```

AST · строки 41–44

```
42 Операция — """Test _python_to_unreal_type on sets without contained type."""
43 В контексте — with self.assertRaises(ToolCallMissingAnnotation)
44   Записывает в _ значение _python_to_unreal_type(set)
```

<a id="sym-2108809"></a>

## test_python_to_unreal_type_dict

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 46 · function

```
test_python_to_unreal_type_dict(self)
```

AST · строки 46–49

```
47 Операция — """Test that _python_to_unreal_type converts dicts to unreal.Map."""
48 Вызывает self.assertEqual(_python_to_unreal_type(dict[str, int]), unreal.Map(str, int))
49 Вызывает self.assertEqual(_python_to_unreal_type(dict[str, str]), unreal.Map(str, str))
```

<a id="sym-2108810"></a>

## test_python_to_unreal_type_dict_unsupported_key_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 51 · function

```
test_python_to_unreal_type_dict_unsupported_key_type(self)
```

AST · строки 51–54

```
52 Операция — """Test that _python_to_unreal_type raises on dicts with non-string keys."""
53 В контексте — with self.assertRaises(ToolCallMissingAnnotation)
54   Записывает в _ значение _python_to_unreal_type(dict[int, str])
```

<a id="sym-2108811"></a>

## test_python_to_unreal_type_dict_no_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 56 · function

```
test_python_to_unreal_type_dict_no_type(self)
```

AST · строки 56–59

```
57 Операция — """Test that _python_to_unreal_type raises on dicts without type."""
58 В контексте — with self.assertRaises(ToolCallMissingAnnotation)
59   Записывает в _ значение _python_to_unreal_type(dict)
```

<a id="sym-2108812"></a>

## test_python_to_unreal_type_dict_missing_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 61 · function

```
test_python_to_unreal_type_dict_missing_type(self)
```

AST · строки 61–64

```
62 Операция — """Test that _python_to_unreal_type raises on dicts with missing types."""
63 В контексте — with self.assertRaises(ToolCallMissingAnnotation)
64   Записывает в _ значение _python_to_unreal_type(dict[str])
```

<a id="sym-2108813"></a>

## test_python_to_unreal_type_optional_list

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 66 · function

```
test_python_to_unreal_type_optional_list(self)
```

AST · строки 66–69

```
67 Операция — """Test that Optional list converts to (Array, None)."""
68 Вызывает self.assertEqual(_python_to_unreal_type(list[int] | None), (unreal.Array(int), None))
```

<a id="sym-2108814"></a>

## test_python_to_unreal_type_optional_dict

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 71 · function

```
test_python_to_unreal_type_optional_dict(self)
```

AST · строки 71–74

```
72 Операция — """Test that Optional dict converts to (Map, None)."""
73 Вызывает self.assertEqual(_python_to_unreal_type(dict[str, str] | None), (unreal.Map(str, str), None))
```

<a id="sym-2108815"></a>

## test_python_to_unreal_type_optional_set

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 76 · function

```
test_python_to_unreal_type_optional_set(self)
```

AST · строки 76–79

```
77 Операция — """Test that Optional set converts to (Set, None)."""
78 Вызывает self.assertEqual(_python_to_unreal_type(set[int] | None), (unreal.Set(int), None))
```

<a id="sym-2108816"></a>

## test_python_to_unreal_type_enum

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 81 · function

```
test_python_to_unreal_type_enum(self)
```

AST · строки 81–90

```
82 Операция — """Test that _python_to_unreal_type handles UEnum properly."""
83 Операция — @unreal.uenum() class ATestEnum(unreal.EnumBase): """A test Enum with values.""" One = unreal.uvalue(0) Two = unreal.uvalue(1) Three = unreal.uvalue(2)
90 Вызывает self.assertEqual(_python_to_unreal_type(ATestEnum), ATestEnum)
```

<a id="sym-2108817"></a>

## test_python_to_unreal_type_struct

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 92 · function

```
test_python_to_unreal_type_struct(self)
```

AST · строки 92–101

```
93 Операция — """Test that _python_to_unreal_type handles UStruct properly."""
94 Операция — @unreal.ustruct() class ATestStruct(unreal.StructBase): """A test Struct with values.""" One = unreal.uproperty(int) Two = unreal.uproperty(str) Three = unreal.uproperty(bool)
101 Вызывает self.assertEqual(_python_to_unreal_type(ATestStruct), ATestStruct)
```

<a id="sym-2108818"></a>

## test_get_signature_unannotated_raises

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 103 · function

```
test_get_signature_unannotated_raises(self)
```

AST · строки 103–109

```
104 Операция — """Test that calling _get_signature on unannotated function raises
    properly."""
106 Вложенное определение — def a_func(a, b):
108 В контексте — with self.assertRaises(ToolCallMissingAnnotation)
109   Записывает в _ значение _get_signature(a_func)
```

<a id="sym-2108819"></a>

## test_get_signature_unannotated_raises::a_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 106 · function

```
test_get_signature_unannotated_raises::a_func(a, b)
```

AST · строки 106–107

```
107 Операция — """Has unannotated params."""
```

<a id="sym-2108820"></a>

## test_get_signature_return_none

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 111 · function

```
test_get_signature_return_none(self)
```

AST · строки 111–116

```
112 Операция — """Test that _get_signature returns proper type for returning None."""
113 Вложенное определение — def a_func(a: int, b: float) -> None:
115 Записывает в _, return_type значение _get_signature(a_func)
116 Вызывает self.assertEqual(return_type, None)
```

<a id="sym-2108821"></a>

## test_get_signature_return_none::a_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 113 · function

```
None test_get_signature_return_none::a_func(a: int, b: float)
```

AST · строки 113–114

```
114 Операция — """Does nothing"""
```

<a id="sym-2108822"></a>

## test_get_signature_basic

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 118 · function

```
test_get_signature_basic(self)
```

AST · строки 118–125

```
119 Операция — """Test that _get_signature on basic types returns correct signature."""
120 Вложенное определение — def a_func(a: int, b: float, c: str, d: bool) -> int:
122 Записывает в param_types значение [int, float, str, bool]
123 Записывает в params, return_type значение _get_signature(a_func)
124 Вызывает self.assertSequenceEqual(params, param_types)
125 Вызывает self.assertEqual(return_type, int)
```

<a id="sym-2108823"></a>

## test_get_signature_basic::a_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 120 · function

```
int test_get_signature_basic::a_func(a: int, b: float, c: str, d: bool)
```

AST · строки 120–121

```
121 Операция — """Does nothing"""
```

<a id="sym-2108824"></a>

## test_get_signature_arrays

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 127 · function

```
test_get_signature_arrays(self)
```

AST · строки 127–137

```
128 Операция — """Test that _get_signature on lists returns correct signature."""
129 Вложенное определение — def a_func(a: list[int], b: list[float], c: list[str],
132 Записывает в param_types значение [ unreal.Array(int), unreal.Array(float), unreal.Array(str), unreal.Array(bool)]
135 Записывает в params, return_type значение _get_signature(a_func)
136 Вызывает self.assertSequenceEqual(params, param_types)
137 Вызывает self.assertEqual(return_type, unreal.Array(int))
```

<a id="sym-2108825"></a>

## test_get_signature_arrays::a_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 129 · function

```
list[int] test_get_signature_arrays::a_func(a: list[int], b: list[float], c: list[str], d: list[bool])
```

AST · строки 129–131

```
131 Операция — """Does nothing"""
```

<a id="sym-2108826"></a>

## test_get_signature_maps

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 139 · function

```
test_get_signature_maps(self)
```

AST · строки 139–149

```
140 Операция — """Test that _get_signature on dicts returns correct signature."""
141 Вложенное определение — def a_func(a: dict[str, int], b: dict[str, float], c: dict[str, str],
144 Записывает в param_types значение [ unreal.Map(str, int), unreal.Map(str, float), unreal.Map(str, str), unreal.Map(str, bool)]
147 Записывает в params, return_type значение _get_signature(a_func)
148 Вызывает self.assertSequenceEqual(params, param_types)
149 Вызывает self.assertEqual(return_type, unreal.Map(str, int))
```

<a id="sym-2108827"></a>

## test_get_signature_maps::a_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 141 · function

```
dict[str,int] test_get_signature_maps::a_func(a: dict[str, int], b: dict[str, float], c: dict[str, str], d: dict[str, bool])
```

AST · строки 141–143

```
143 Операция — """Does nothing"""
```

<a id="sym-2108828"></a>

## test_get_signature_sets

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 151 · function

```
test_get_signature_sets(self)
```

AST · строки 151–161

```
152 Операция — """Test that _get_signature on sets returns correct signature."""
153 Вложенное определение — def a_func(a: set[int], b: set[float], c: set[str],
156 Записывает в param_types значение [ unreal.Set(int), unreal.Set(float), unreal.Set(str), unreal.Set(bool)]
159 Записывает в params, return_type значение _get_signature(a_func)
160 Вызывает self.assertSequenceEqual(params, param_types)
161 Вызывает self.assertEqual(return_type, unreal.Set(int))
```

<a id="sym-2108829"></a>

## test_get_signature_sets::a_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 153 · function

```
set[int] test_get_signature_sets::a_func(a: set[int], b: set[float], c: set[str], d: set[bool])
```

AST · строки 153–155

```
155 Операция — """Does nothing"""
```

<a id="sym-2108830"></a>

## test_get_signature_object_class

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 163 · function

```
test_get_signature_object_class(self)
```

AST · строки 163–171

```
164 Операция — """Test that _get_signature on object/class returns correct signature."""
165 Вложенное определение — def a_func(a: unreal.Object, b: unreal.Class) -> unreal.Object:
167 Записывает в param_types значение [ unreal.Object, unreal.Class]
169 Записывает в params, return_type значение _get_signature(a_func)
170 Вызывает self.assertSequenceEqual(params, param_types)
171 Вызывает self.assertEqual(return_type, unreal.Object)
```

<a id="sym-2108831"></a>

## test_get_signature_object_class::a_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 165 · function

```
unreal.Object test_get_signature_object_class::a_func(a: unreal.Object, b: unreal.Class)
```

AST · строки 165–166

```
166 Операция — """Does nothing"""
```

<a id="sym-2108832"></a>

## test_none_returns_none

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 176 · function

```
test_none_returns_none(self)
```

AST · строки 176–177

```
177 Вызывает self.assertIsNone(_get_default_value_for_type(None))
```

<a id="sym-2108833"></a>

## test_tuple_optional_returns_none

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 179 · function

```
test_tuple_optional_returns_none(self)
```

AST · строки 179–182

```
180 Операция — """(Type, None) tuples representing Optional types should return None."""
181 Вызывает self.assertIsNone(_get_default_value_for_type((unreal.Object, None)))
182 Вызывает self.assertIsNone(_get_default_value_for_type((unreal.Map(str, str), None)))
```

<a id="sym-2108834"></a>

## test_tuple_non_optional_falls_through

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 184 · function

```
test_tuple_non_optional_falls_through(self)
```

AST · строки 184–187

```
185 Операция — """Tuples that don't match (Type, None) are not treated as Optional."""
186 В контексте — with self.assertRaises(AssertionError)
187   Вызывает _get_default_value_for_type((unreal.Object, unreal.Object))
```

<a id="sym-2108835"></a>

## test_object_type_returns_none

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 189 · function

```
test_object_type_returns_none(self)
```

AST · строки 189–190

```
190 Вызывает self.assertIsNone(_get_default_value_for_type(unreal.Object))
```

<a id="sym-2108836"></a>

## test_array_type_returns_itself

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 192 · function

```
test_array_type_returns_itself(self)
```

AST · строки 192–194

```
193 Записывает в t значение unreal.Array(int)
194 Вызывает self.assertEqual(_get_default_value_for_type(t), t)
```

<a id="sym-2108837"></a>

## test_map_type_returns_itself

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 196 · function

```
test_map_type_returns_itself(self)
```

AST · строки 196–198

```
197 Записывает в t значение unreal.Map(str, str)
198 Вызывает self.assertEqual(_get_default_value_for_type(t), t)
```

<a id="sym-2108838"></a>

## test_no_param_annotations

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 204 · function

```
test_no_param_annotations(self)
```

AST · строки 204–215

```
205 Операция — """Test tool call on method with no param annotations raises exception.

    """
208 В контексте — with self.assertRaises(ToolCallMissingAnnotation)
209   Операция — @unreal.uclass() class UnannotatedToolset(unreal.ToolsetDefinition): """Python-defined Toolset with no param annotations.""" @tool_call @staticmethod def method_one(input_one, input_two) -> int: return input_one + input_two
```

<a id="sym-2108839"></a>

## method_one

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 214 · function

```
int method_one(input_one, input_two)
```

AST · строки 214–215

```
215 Возвращает input_one + input_two
```

<a id="sym-2108840"></a>

## test_no_exception_with_annotations

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 217 · function

```
test_no_exception_with_annotations(self)
```

AST · строки 217–227

```
218 Операция — """Test tool call with annotations present works properly."""
219 Операция — @unreal.uclass() class AnnotatedToolset(unreal.ToolsetDefinition): """Python-defined Toolset with annotations.""" @tool_call @staticmethod def method_one(input_one: int, input_two: int) -> int: return input_one + input_two
226 Записывает в cdo значение unreal.get_default_object(AnnotatedToolset)
227 Вызывает self.assertIsNotNone(cdo)
```

<a id="sym-2108841"></a>

## method_one

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 224 · function

```
int method_one(input_one: int, input_two: int)
```

AST · строки 224–225

```
225 Возвращает input_one + input_two
```

<a id="sym-2108842"></a>

## test_tool_call_simple_types

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 233 · function

```
test_tool_call_simple_types(self)
```

AST · строки 233–238

```
234 Операция — """Test tool_call on method with simple types."""
235 Вложенное определение — def method(a: int, b: str, c: float, d: bool) -> bool:
237 Записывает в ufunc значение tool_call(method)
238 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108843"></a>

## test_tool_call_simple_types::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 235 · function

```
bool test_tool_call_simple_types::method(a: int, b: str, c: float, d: bool)
```

AST · строки 235–236

```
236 Операция — """."""
```

<a id="sym-2108844"></a>

## test_tool_call_list_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 240 · function

```
test_tool_call_list_params(self)
```

AST · строки 240–245

```
241 Операция — """Test tool_call on method with list param."""
242 Вложенное определение — def method(a: list[int], b: str, c: float, d: bool) -> list[int]:
244 Записывает в ufunc значение tool_call(method)
245 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108845"></a>

## test_tool_call_list_params::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 242 · function

```
list[int] test_tool_call_list_params::method(a: list[int], b: str, c: float, d: bool)
```

AST · строки 242–243

```
243 Операция — """."""
```

<a id="sym-2108846"></a>

## test_tool_call_dict_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 247 · function

```
test_tool_call_dict_params(self)
```

AST · строки 247–252

```
248 Операция — """Test tool_call on method with dict param."""
249 Вложенное определение — def method(a: dict[str, int]) -> dict[str, int]:
251 Записывает в ufunc значение tool_call(method)
252 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108847"></a>

## test_tool_call_dict_params::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 249 · function

```
dict[str,int] test_tool_call_dict_params::method(a: dict[str, int])
```

AST · строки 249–250

```
250 Операция — """."""
```

<a id="sym-2108848"></a>

## test_tool_call_set_params

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 254 · function

```
test_tool_call_set_params(self)
```

AST · строки 254–259

```
255 Операция — """Test tool_call on method with set param."""
256 Вложенное определение — def method(a: set[int], b: str, c: float, d: bool) -> bool:
258 Записывает в ufunc значение tool_call(method)
259 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108849"></a>

## test_tool_call_set_params::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 256 · function

```
bool test_tool_call_set_params::method(a: set[int], b: str, c: float, d: bool)
```

AST · строки 256–257

```
257 Операция — """."""
```

<a id="sym-2108850"></a>

## test_tool_call_no_return

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 261 · function

```
test_tool_call_no_return(self)
```

AST · строки 261–266

```
262 Операция — """Test tool_call with no annotated return value."""
263 Вложенное определение — def method(a: int):
265 Записывает в ufunc значение tool_call(method)
266 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108851"></a>

## test_tool_call_no_return::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 263 · function

```
test_tool_call_no_return::method(a: int)
```

AST · строки 263–264

```
264 Операция — """."""
```

<a id="sym-2108852"></a>

## test_tool_call_optional_dict_param

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 268 · function

```
test_tool_call_optional_dict_param(self)
```

AST · строки 268–274

```
269 Операция — """Test tool_call on method with optional dict param."""
270 Вложенное определение — def method(a: str, tags: dict[str, str] | None = None) -> list[str]:
273 Записывает в ufunc значение tool_call(method)
274 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108853"></a>

## test_tool_call_optional_dict_param::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 270 · function

```
list[str] test_tool_call_optional_dict_param::method(a: str, tags: dict[str, str] | None = None)
```

AST · строки 270–272

```
271 Операция — """."""
272 Возвращает []
```

<a id="sym-2108854"></a>

## test_tool_call_optional_list_param

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 276 · function

```
test_tool_call_optional_list_param(self)
```

AST · строки 276–282

```
277 Операция — """Test tool_call on method with optional list param."""
278 Вложенное определение — def method(a: str, items: list[str] | None = None) -> list[str]:
281 Записывает в ufunc значение tool_call(method)
282 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108855"></a>

## test_tool_call_optional_list_param::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 278 · function

```
list[str] test_tool_call_optional_list_param::method(a: str, items: list[str] | None = None)
```

AST · строки 278–280

```
279 Операция — """."""
280 Возвращает []
```

<a id="sym-2108856"></a>

## test_tool_call_optional_set_param

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 284 · function

```
test_tool_call_optional_set_param(self)
```

AST · строки 284–290

```
285 Операция — """Test tool_call on method with optional set param."""
286 Вложенное определение — def method(a: str, items: set[str] | None = None) -> bool:
289 Записывает в ufunc значение tool_call(method)
290 Вызывает self.assertTrue(isinstance(ufunc, unreal.FunctionDef))
```

<a id="sym-2108857"></a>

## test_tool_call_optional_set_param::method

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 286 · function

```
bool test_tool_call_optional_set_param::method(a: str, items: set[str] | None = None)
```

AST · строки 286–288

```
287 Операция — """."""
288 Возвращает True
```

<a id="sym-2108858"></a>

## test_with_raising

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 296 · function

```
test_with_raising(self)
```

AST · строки 296–306

```
297 Операция — """Test tool exceptions with tool_raising_exceptions."""
298 В контексте — with tool_raising_exceptions(): # Test two different ways of asserting on raise.
300   В контексте — with self.assertRaisesRegex(RuntimeError, 'NameError') as context
301     Вызывает ErrorProneToolset.bad_tool('ignore')
302   Вызывает self.assertIn('NameError: Bad tool bad', str(context.exception))
304   В контексте — with self.assertRaises(RuntimeError) as context
305     Вызывает ErrorProneToolset.bad_tool('ignore')
306   Вызывает self.assertIn('NameError: Bad tool bad', str(context.exception))
```

<a id="sym-2108859"></a>

## test_without_raising

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_tool_call.py, строка 308 · function

```
test_without_raising(self)
```

AST · строки 308–321

```
309 Операция — """Test tool exceptions without tool_raising_exceptions.

    In the normal case, without a tool_raising_exceptions context,
    exceptions raised by tool calls are caught and sent to
    unreal.SystemLibrary.raise_script_error so that the C++ side of the
    toolset registry can examine them and pass them on to the agent.
    """
316 Защищённый блок — try
317   Вызывает ErrorProneToolset.bad_tool('ignore')
318   Обработчик исключения — except Exception as exc
319     Вызывает self.fail( 'Tool call raised exception to Python unexpectedly, ' f'without using tool_raising_exceptions: {exc}')
```

<a id="sym-2108860"></a>

## setUp

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_toolset_registry.py, строка 13 · function

```
setUp(self)
```

AST · строки 13–17

```
14 Операция — """Ensure that demo toolset is unregistered."""
15 Записывает в registry значение unreal.ToolsetRegistry
16 Если registry.is_toolset_class_registered(DemoPythonToolset)
17   Вызывает registry.unregister_toolset_class(DemoPythonToolset)
```

<a id="sym-2108861"></a>

## tearDown

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_toolset_registry.py, строка 19 · function

```
tearDown(self)
```

AST · строки 19–22

```
20 Операция — """Clean up."""
21 Записывает в registry значение unreal.ToolsetRegistry
22 Вызывает registry.unregister_toolset_class(DemoPythonToolset)
```

<a id="sym-2108862"></a>

## test_is_available

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_toolset_registry.py, строка 24 · function

```
test_is_available(self)
```

AST · строки 24–26

```
25 Операция — """"Ensure the toolset registry is available in the editor."""
26 Вызывает self.assertTrue(unreal.ToolsetRegistry.is_available())
```

<a id="sym-2108863"></a>

## test_register_unregister_toolset

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_toolset_registry.py, строка 28 · function

```
test_register_unregister_toolset(self)
```

AST · строки 28–35

```
29 Операция — """Test that we can register and unregister toolset."""
30 Записывает в registry значение unreal.ToolsetRegistry
31 Вызывает self.assertFalse(registry.is_toolset_class_registered(DemoPythonToolset))
32 Вызывает registry.register_toolset_class(DemoPythonToolset)
33 Вызывает self.assertTrue(registry.is_toolset_class_registered(DemoPythonToolset))
34 Вызывает registry.unregister_toolset_class(DemoPythonToolset)
35 Вызывает self.assertFalse(registry.is_toolset_class_registered(DemoPythonToolset))
```

<a id="sym-2108864"></a>

## _patch_unittest_runner

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 58 · function

```
(Generator[FakeTickableUnrealModule,None,None]) _patch_unittest_runner()
```

AST · строки 58–96

```
61 Операция — """Patch unittest runner with thread local fakes."""
62 В контексте — with CustomThreadCoroutineExecutor.create() as ( executor, fake_unreal_module, _, _ ): # Patch _run_suite_on_asyncio_loop() so that the fake unreal module # is available on the thread.
67   Записывает в real_run_suite_on_asyncio_loop значение ( # pylint: disable-next=protected-access unittest_runner._run_suite_on_asyncio_loop )
72   Вложенное определение — def _run_suite_on_asyncio_loop(
84   В контексте — with ( mock.patch.object( # pylint: disable=protected-access unittest_runner._thread_local_storage, 'get_or_create_executor', return_value=executor ) as _, mock.patch.object( unittest_runner, '_run_suite_on_asyncio_loop', _run_suite_on_asyncio_loop ) as _, )
96     Передаёт управление итератору — yield fake_unreal_module
```

<a id="sym-2108865"></a>

## _patch_unittest_runner::_run_suite_on_asyncio_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 72 · function

```
Any _patch_unittest_runner::_run_suite_on_asyncio_loop( test_suite: unittest.TestSuite, run_options: SingleTestRunOptions, loop: AbstractEventLoop )
```

AST · строки 72–82

```
77 В контексте — with FakeTickableUnrealModule.install( fake_unreal=fake_unreal_module ) as _
80   Возвращает real_run_suite_on_asyncio_loop( test_suite, run_options, loop )
```

<a id="sym-2108866"></a>

## capture_output

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 100 · function

```
(Generator[tuple[StringIO,StringIO,Callable[[],str]],None,None]) capture_output()
```

AST · строки 100–116

```
103 Операция — """Capture stdout and stderr for this context.

    Yields:
        (output_stream, error_stream, get_output) where
        output_stream is a fake stdout stream, error_stream is a fake
        stderr stream and get_output is a callable that returns the
        contents of output_stream and error_stream.
    """
111 В контексте — with StringIO() as output_stream, StringIO() as error_stream
112   Передаёт управление итератору — yield ( output_stream, error_stream, lambda: '\n'.join((output_stream.getvalue(), error_stream.getvalue())) )
```

<a id="sym-2108867"></a>

## _setup

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 119 · function

```
Generator[None,None,None] _setup(self)
```

AST · строки 119–125

```
120 Операция — """Patch in a fake unreal module."""
121 В контексте — with self._patch_unittest_runner() as self._fake_unreal
122   Защищённый блок — try
123     Передаёт управление итератору — yield
124   finally
125     Вызывает clear_last_test_results()
```

<a id="sym-2108868"></a>

## discover_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 127 · function

```
unittest.TestCase discover_test(self, name: str)
```

AST · строки 127–144

```
128 Операция — """Discover a test in TEST_MODULE

    Args:
        name: Name of the test to find.

    Returns:
        Test case.
    """
136 Записывает в tests значение discover_tests( TestSearchOptions( test_module_glob=self.TEST_MODULE, test_name_globs=set((f'*.{name}',)) ) )
142 Вызывает self.assertEqual(len(tests), 1, msg=str(tests))
143 Операция — assert len(tests) == 1
144 Возвращает tests[0]
```

<a id="sym-2108869"></a>

## get_short_test_case_ids

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 146 · function

```
Sequence[str] get_short_test_case_ids( self, test_cases: Sequence[unittest.TestCase] )
```

AST · строки 146–172

```
149 Операция — """Get short IDs of test cases.

    Args:
        test_cases: Test cases to query.

    Returns:
        List of test case IDs with the package name removed.
    """
157 Записывает в fully_qualified_module_name значение ( f'{TestSearchOptions().root_module}.{self.TEST_MODULE}.' )
160 Обновляет short_test_case_ids операцией : list[str] = с []
161 Цикл — for test_case in test_cases
162   Записывает в test_case_id значение test_case.id()
163   Вызывает self.assertTrue( test_case_id.startswith(fully_qualified_module_name), msg=( f'{test_case_id} does not start with ' f'{fully_qualified_module_name}' ) )
170   Вызывает short_test_case_ids.append( test_case_id[len(fully_qualified_module_name):])
172 Возвращает tuple(sorted(short_test_case_ids))
```

<a id="sym-2108870"></a>

## wait_for_test_completion

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 174 · function

```
bool wait_for_test_completion( self, result_future: Future[bool] )
```

AST · строки 174–200

```
177 Операция — """Wait for test(s) to complete.

    Args:
        result_future: Future to poll for completion.

    Returns:
        Value of result.
    """
185 Записывает в deadline значение datetime.now() + self._TEST_TIMEOUT
186 Цикл с условием — while True
187   Если datetime.now() > deadline
188     Выбрасывает исключение — raise TimeoutError()
189   Записывает в start_time значение perf_counter()
190   Вызывает self._fake_unreal.tick()
192   Записывает в elapsed значение perf_counter() - start_time
193   Защищённый блок — try
194     Вызывает result_future.result( timeout=max(self._fake_unreal.DELTA_TIME - elapsed, 0.01) )
197     Выходит из ближайшего цикла или switch — break
198     Обработчик исключения — except TimeoutError
199       Переходит к следующей итерации — continue
200 Возвращает result_future.result()
```

<a id="sym-2108871"></a>

## test_all_fields_have_defaults

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 206 · function

```
test_all_fields_have_defaults(self)
```

AST · строки 206–215

```
207 Операция — """Ensure all fields have default values."""
208 Записывает в search_options значение TestSearchOptions()
209 Вызывает self.assertNotEqual(search_options.root_module, '')
210 Вызывает self.assertNotEqual(search_options.test_module_glob, '')
211 Вызывает self.assertSetEqual(search_options.test_name_globs, set())
212 Вызывает self.assertNotEqual(search_options.test_module_filename_glob, '')
213 Вызывает self.assertTrue( search_options.test_module_filename_glob.endswith('.py'), msg=search_options.test_module_filename_glob)
```

<a id="sym-2108872"></a>

## test_creates_new_loader_for_each_root_package

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 221 · function

```
test_creates_new_loader_for_each_root_package(self)
```

AST · строки 221–225

```
222 Операция — """Ensure a loader is created for different root packages."""
223 Записывает в loader1 значение _get_test_loader_by_root_package('bish.bash')
224 Записывает в loader2 значение _get_test_loader_by_root_package('foo.bar')
225 Вызывает self.assertIsNot(loader1, loader2)
```

<a id="sym-2108873"></a>

## test_filter_by_package

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 227 · function

```
test_filter_by_package(self)
```

AST · строки 227–243

```
228 Операция — """Test filtering tests by package."""
229 Записывает в tests значение discover_tests( TestSearchOptions( root_module=( f'{_unittest_runner_test_cases.__name__}' ), test_module_glob=self.TEST_MODULE, ) )
237 Вызывает self.assertSequenceEqual( self.get_short_test_case_ids(tests), ( self.TEST_ASYNC_ID, self.TEST_ERROR_ID, self.TEST_FAIL_ID, self.TEST_SUCCEED_ID, ) )
```

<a id="sym-2108874"></a>

## test_filter_by_module

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 245 · function

```
test_filter_by_module(self)
```

AST · строки 245–254

```
246 Операция — """Test filtering tests by module"""
247 Записывает в tests значение discover_tests(self.SEARCH_OPTIONS)
248 Вызывает self.assertSequenceEqual( self.get_short_test_case_ids(tests), ( self.TEST_ASYNC_ID, self.TEST_ERROR_ID, self.TEST_FAIL_ID, self.TEST_SUCCEED_ID, ) )
```

<a id="sym-2108875"></a>

## test_filter_by_name

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 256 · function

```
test_filter_by_name(self)
```

AST · строки 256–267

```
257 Операция — """Test filtering tests by name"""
258 Записывает в tests значение discover_tests( TestSearchOptions( test_module_glob=self.TEST_MODULE, test_name_globs=set(('*.test_er*', '*succeed')) ) )
264 Вызывает self.assertSequenceEqual( self.get_short_test_case_ids(tests), (self.TEST_ERROR_ID, self.TEST_SUCCEED_ID) )
```

<a id="sym-2108876"></a>

## run_test_capture_output

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 273 · function

```
tuple[bool,str,str] run_test_capture_output( self, name: str, verbosity: int = SingleTestRunOptions().verbosity )
```

AST · строки 273–300

```
277 Операция — """Run a test and capture its output.

    Args:
        name: Name of the test to run.
        verbosity: Verbosity of the test's output.

    Returns:
        (successful, output, error_output) tuple.
    """
286 Записывает в test значение self.discover_test(name)
287 В контексте — with self.capture_output() as ( output_stream, error_stream, get_output )
290   Записывает в result значение self.wait_for_test_completion( run_test( test, run_options=SingleTestRunOptions( verbosity=verbosity, output_stream=output_stream, error_stream=error_stream ) ) )
300   Возвращает (result, get_output(), error_stream.getvalue())
```

<a id="sym-2108877"></a>

## test_run_successful_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 303 · function

```
test_run_successful_test(self)
```

AST · строки 303–310

```
304 Операция — """Test running a successful test."""
305 Записывает в successful, output, error_output значение ( self.run_test_capture_output(self.TEST_SUCCEED_ID) )
308 Вызывает self.assertIn(self.TEST_SUCCEED_ID, output)
309 Вызывает self.assertTrue(successful, msg=output)
310 Вызывает self.assertEqual(error_output, '')
```

<a id="sym-2108878"></a>

## test_run_test_low_verbosity

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 313 · function

```
test_run_test_low_verbosity(self)
```

AST · строки 313–321

```
314 Операция — """Test running a test with low verbosity."""
315 Записывает в successful, output, error_output значение self.run_test_capture_output( self.TEST_SUCCEED_ID, verbosity=1 )
319 Вызывает self.assertNotIn(self.TEST_SUCCEED_ID, output)
320 Вызывает self.assertTrue(successful, msg=output)
321 Вызывает self.assertEqual(error_output, '')
```

<a id="sym-2108879"></a>

## test_run_failing_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 324 · function

```
test_run_failing_test(self)
```

AST · строки 324–342

```
325 Операция — """Test running a failing test."""
326 Цикл — for name, expected_error in ( ( self.TEST_FAIL_ID, 'self.assertTrue(False)' ), ( self.TEST_ERROR_ID, 'SyntaxError' ) )
336   В контексте — with self.subTest(name)
337     Записывает в successful, output, error_output значение ( self.run_test_capture_output(name) )
340     Вызывает self.assertIn(name, output)
341     Вызывает self.assertFalse(successful, msg=output)
342     Вызывает self.assertIn(expected_error, error_output)
```

<a id="sym-2108880"></a>

## test_run_async_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 345 · function

```
test_run_async_test(self)
```

AST · строки 345–352

```
346 Операция — """Test running an async test."""
347 Записывает в successful, output, error_output значение self.run_test_capture_output( self.TEST_ASYNC_ID )
350 Вызывает self.assertIn(self.TEST_ASYNC_ID, output)
351 Вызывает self.assertTrue(successful, msg=output)
352 Вызывает self.assertEqual(error_output, '')
```

<a id="sym-2108881"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 358 · function

```
__init__(self)
```

AST · строки 358–361

```
359 Операция — """Initialize an empty handler."""
360 Обновляет self.completed операцией : list[unittest.TestCase] = с []
361 Записывает в self.successful значение True
```

<a id="sym-2108882"></a>

## __call__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 363 · function

```
None __call__( self, test_cases: Sequence[unittest.TestCase], successful: bool )
```

AST · строки 363–373

```
366 Операция — """Called when a test completes.

    Args:
        test_cases: Completed test case(s).
        successful: Whether the test case(s) completed sucessfully.
    """
372 Вызывает self.completed.extend(test_cases)
373 Записывает в self.successful значение self.successful and successful
```

<a id="sym-2108883"></a>

## _assert_last_test_result

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 402 · function

```
_assert_last_test_result( self, tests: Sequence[unittest.TestCase], expected_result: bool | None )
```

AST · строки 402–416

```
407 Операция — """Ensure the last result of all specified tests matches.

    Args:
        tests: Tests to query the last result of.
        expected_result: Expected result of all tests.
    """
413 Вызывает self.assertDictEqual( {test.id(): get_last_test_result(test.id()) for test in tests}, {test.id(): expected_result for test in tests}, )
```

<a id="sym-2108884"></a>

## test_no_tests

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 419 · function

```
test_no_tests(self)
```

AST · строки 419–435

```
420 Операция — """Test running with no tests."""
421 Записывает в handler значение OnTestCompletionHandler()
422 Записывает в all_handler значение OnTestCompletionHandler()
423 Записывает в result значение self.wait_for_test_completion( run_tests( (), TestRunOptions( on_complete=handler, on_all_complete=all_handler) ) )
431 Вызывает self.assertSequenceEqual(handler.completed, [])
432 Вызывает self.assertFalse(handler.successful)
433 Вызывает self.assertEqual(handler.successful, result)
434 Вызывает self.assertSequenceEqual(handler.completed, all_handler.completed)
435 Вызывает self.assertEqual(handler.successful, all_handler.successful)
```

<a id="sym-2108885"></a>

## test_run_one_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 438 · function

```
test_run_one_test(self)
```

AST · строки 438–482

```
439 Операция — """Test running one test at a time."""
440 Цикл — for search_options, expected_success, expected_test_case_ids in ( self.TEST_CASES )
443   В контексте — with self.subTest(search_options=search_options)
444     Вызывает clear_last_test_results()
445     Записывает в handler значение OnTestCompletionHandler()
446     Записывает в all_handler значение OnTestCompletionHandler()
447     Записывает в tests значение discover_tests(search_options=search_options)
448     Вызывает self._assert_last_test_result(tests, None)
449     В контексте — with self.capture_output() as ( output_stream, error_stream, get_output )
452       Записывает в result значение self.wait_for_test_completion( run_tests( tests, run_options=TestRunOptions( on_complete=handler, on_all_complete=all_handler, output_stream=output_stream, error_stream=error_stream ) ) )
463       Вызывает self.assertEqual( handler.successful, expected_success, msg=get_output() )
466       Вызывает self.assertEqual( result, expected_success, msg=get_output() )
469       Вызывает self.assertSequenceEqual( self.get_short_test_case_ids(handler.completed), expected_test_case_ids, msg=get_output() )
474       Вызывает self.assertEqual( all_handler.successful, handler.successful, msg=get_output() )
478       Вызывает self.assertEqual( all_handler.completed, handler.completed, msg=get_output() )
482       Вызывает self._assert_last_test_result(tests, expected_success)
```

<a id="sym-2108886"></a>

## test_run_multiple

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 485 · function

```
test_run_multiple(self)
```

AST · строки 485–512

```
486 Операция — """Test running multiple tests."""
487 Записывает в handler значение OnTestCompletionHandler()
488 В контексте — with self.capture_output() as ( output_stream, error_stream, get_output )
491   Записывает в result значение self.wait_for_test_completion( run_tests( discover_tests( TestSearchOptions(test_module_glob=self.TEST_MODULE) ), run_options=TestRunOptions( on_complete=handler, output_stream=output_stream, error_stream=error_stream ) ) )
503   Вызывает self.assertFalse(handler.successful, msg=get_output())
504   Вызывает self.assertEqual(result, handler.successful, msg=get_output())
505   Вызывает self.assertSequenceEqual( self.get_short_test_case_ids(handler.completed), ( self.TEST_ASYNC_ID, self.TEST_ERROR_ID, self.TEST_FAIL_ID, self.TEST_SUCCEED_ID ), msg=get_output() )
```

<a id="sym-2108887"></a>

## test_discover_and_run_tests

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/test_unittest_runner.py, строка 515 · function

```
test_discover_and_run_tests(self)
```

AST · строки 515–551

```
516 Операция — """Test discovering and running tests."""
517 Записывает в handler значение OnTestCompletionHandler()
518 Записывает в all_handler значение OnTestCompletionHandler()
519 В контексте — with self.capture_output() as ( output_stream, error_stream, get_output )
522   Записывает в tests, result_future значение discover_and_run_tests( self.SUCCESS_SEARCH_OPTIONS, run_options=TestRunOptions( on_complete=handler, on_all_complete=all_handler, output_stream=output_stream, error_stream=error_stream ) )
531   Записывает в result значение self.wait_for_test_completion(result_future)
532   Вызывает self.assertSequenceEqual( self.get_short_test_case_ids(tests), (UnittestRunnerTestCase.TEST_SUCCEED_ID,), msg=get_output() )
537   Вызывает self.assertTrue(handler.successful, msg=get_output())
538   Вызывает self.assertEqual(handler.successful, result, msg=get_output())
539   Вызывает self.assertSequenceEqual( self.get_short_test_case_ids(handler.completed), (UnittestRunnerTestCase.TEST_SUCCEED_ID,), msg=get_output() )
544   Вызывает self.assertEqual( all_handler.successful, handler.successful, msg=get_output() )
548   Вызывает self.assertEqual( all_handler.completed, handler.completed, msg=get_output() )
```

<a id="sym-2108888"></a>

## assertToolRaisesRuntimeError

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/toolset_testcase.py, строка 15 · function

```
assertToolRaisesRuntimeError(self)
```

AST · строки 15–17

```
16 В контексте — with tool_raising_exceptions(), self.assertRaises(RuntimeError) as cm
17   Передаёт управление итератору — yield cm
```

<a id="sym-2108889"></a>

## setUpClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/toolset_testcase.py, строка 24 · function

```
setUpClass(cls)
```

AST · строки 24–25

```
25 Вызывает unreal.ToolsetRegistry.register_toolset_class(DemoPythonToolset)
```

<a id="sym-2108890"></a>

## tearDownClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/toolset_testcase.py, строка 28 · function

```
tearDownClass(cls)
```

AST · строки 28–29

```
29 Вызывает unreal.ToolsetRegistry.unregister_toolset_class(DemoPythonToolset)
```

<a id="sym-2108891"></a>

## setUpClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/toolset_testcase.py, строка 35 · function

```
setUpClass(cls)
```

AST · строки 35–36

```
36 Вызывает unreal.ToolsetRegistry.register_toolset_class(ErrorProneToolset)
```

<a id="sym-2108892"></a>

## tearDownClass

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/toolset_testcase.py, строка 39 · function

```
tearDownClass(cls)
```

AST · строки 39–40

```
40 Вызывает unreal.ToolsetRegistry.unregister_toolset_class(ErrorProneToolset)
```

<a id="sym-2108893"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 41 · function

```
__init__(self)
```

AST · строки 41–45

```
42 Операция — """Initialize defaults."""
43 Вызывает self.__dict__.setdefault( 'get_or_create_executor', EditorThreadCoroutineExecutor.get_or_create )
```

<a id="sym-2108894"></a>

## _get_or_create_executor

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 51 · function

```
EditorThreadCoroutineExecutor _get_or_create_executor()
```

AST · строки 51–57

```
52 Операция — """Get or create the coroutine executor for this thread.

    Returns:
        Potentially thread local, editor thread coroutine executor.
    """
57 Возвращает _thread_local_storage.get_or_create_executor()
```

<a id="sym-2108895"></a>

## __call__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 63 · function

```
None __call__( self, test_cases: Sequence[unittest.TestCase], successful: bool )
```

AST · строки 63–72

```
67 Операция — """Called when a test completes.

    Args:
        test_cases: Completed test case(s).
        successful: Whether the test case(s) completed sucessfully.
    """
```

<a id="sym-2108896"></a>

## _unhandled_test_completion

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 75 · function

```
None _unhandled_test_completion( test_cases: Sequence[unittest.TestCase], successful: bool )
```

AST · строки 75–79

```
78 Операция — """Test completion that does nothing."""
79 Записывает в _ значение (test_cases, successful)
```

<a id="sym-2108897"></a>

## _get_test_cases_from_suite

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 82 · function

```
Sequence[unittest.TestCase] _get_test_cases_from_suite( suite: unittest.TestSuite )
```

AST · строки 82–96

```
85 Операция — """Get test cases from a test suite.

    Args:
        suite: Suite to search.
    """
90 Обновляет test_cases операцией : list[unittest.TestCase] = с []
91 Цикл — for maybe_test in suite
92   Если isinstance(maybe_test, unittest.TestSuite)
93     Вызывает test_cases.extend(_get_test_cases_from_suite(maybe_test))
94   Иначе
95     Вызывает test_cases.append(maybe_test)
96 Возвращает test_cases
```

<a id="sym-2108898"></a>

## _filter_test_cases

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 99 · function

```
Sequence[unittest.TestCase] _filter_test_cases( test_cases: Sequence[unittest.TestCase], test_name_globs: set[str], )
```

AST · строки 99–118

```
103 Операция — """Filter test cases by a set of globs.

    Args:
        test_cases: Test cases for filter.
        test_name_globs: Globs used to filter test cases. If this empty, test
            cases are not filtered.
    """
110 Если not test_name_globs
111   Возвращает test_cases
112 Обновляет filtered_test_cases операцией : list[unittest.TestCase] = с []
113 Цикл — for test_case in test_cases
114   Цикл — for test_name_glob in test_name_globs
115     Если fnmatch(test_case.id(), test_name_glob)
116       Вызывает filtered_test_cases.append(test_case)
117       Выходит из ближайшего цикла или switch — break
118 Возвращает filtered_test_cases
```

<a id="sym-2108899"></a>

## test_module_filename_glob

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 137 · function

```
str test_module_filename_glob(self)
```

AST · строки 137–139

```
138 Операция — """Glob that matches a test module filename."""
139 Возвращает f'{self.test_module_glob}.py'
```

<a id="sym-2108900"></a>

## _get_test_loader_by_root_package

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 147 · function

```
(unittest.TestLoader) _get_test_loader_by_root_package(module_or_package_name: str)
```

AST · строки 147–158

```
149 Операция — """Get or create a test loader for a root package.

    Args:
        module_or_package_name: Fully qualified module or package name.

    Returns:
        TestLoader instance.
    """
157 Записывает в root_package_name значение module_or_package_name.split('.', maxsplit=1)[0]
158 Возвращает _test_loader_by_root_package[root_package_name]
```

<a id="sym-2108901"></a>

## discover_tests

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 161 · function

```
Sequence[unittest.TestCase] discover_tests( search_options: TestSearchOptions | None = None )
```

AST · строки 161–179

```
164 Операция — """Discover tests.

    Args:
        search_options: Options used to search for tests.

    Returns:
        Discovered test cases.
    """
172 Записывает в search_options значение search_options or TestSearchOptions()
173 Возвращает _filter_test_cases( _get_test_cases_from_suite( _get_test_loader_by_root_package( search_options.root_module).discover( search_options.root_module, search_options.test_module_filename_glob)), search_options.test_name_globs)
```

<a id="sym-2108902"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 187 · function

```
__init__( self, test_cases: Sequence[unittest.TestCase], on_complete: OnTestCompletion, on_all_complete: OnTestCompletion)
```

AST · строки 187–211

```
191 Операция — """Initialize the instance.

    Args:
        test_cases: Test cases that will be aggregated in a single
            completion.
        on_complete: Called when some test cases complete.
        on_all_complete: Called when all test cases are complete.
    """
199 Записывает в self._successful значение True
200 Записывает в self._test_cases значение tuple(test_cases)
201 Записывает в self._pending_test_case_ids значение ( set(test_case.id() for test_case in test_cases))
203 Записывает в self._on_complete значение on_complete
204 Записывает в self._on_all_complete значение on_all_complete
205 Обновляет self._on_all_complete_future операцией : Future[bool] = с Future()
207 Цикл — for test_case_id in self._pending_test_case_ids
208   Защищённый блок — try
209     Записывает в _ значение self._test_results_by_id.pop(test_case_id)
210     Обработчик исключения — except KeyError
211       Операция — pass
```

<a id="sym-2108903"></a>

## on_all_complete_future

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 214 · function

```
Future[bool] on_all_complete_future(self)
```

AST · строки 214–216

```
215 Операция — """Resolves when all tests are complete."""
216 Возвращает self._on_all_complete_future
```

<a id="sym-2108904"></a>

## on_complete

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 218 · function

```
None on_complete( self, test_cases: Sequence[unittest.TestCase], successful: bool )
```

AST · строки 218–239

```
222 Операция — """Handle completion calling on_completed if all tests have finished.

    Args:
        test_cases: Completed test cases.
        successful: Whether the specified test cases completed
            successfully.
    """
229 Вызывает self._on_complete(test_cases, successful)
230 Записывает в self._successful значение self._successful and successful
231 Цикл — for test_case in test_cases
232   Записывает в test_case_id значение test_case.id()
233   Вызывает self._pending_test_case_ids.remove(test_case_id)
234   Записывает в self._test_results_by_id[test_case_id] значение successful
235 Если not self._pending_test_case_ids
236   Защищённый блок — try
237     Вызывает self._on_all_complete(self._test_cases, self._successful)
238   finally
239     Вызывает self._on_all_complete_future.set_result(self._successful)
```

<a id="sym-2108905"></a>

## get_last_test_result

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 242 · function

```
bool|None get_last_test_result(cls, test_id: str)
```

AST · строки 242–252

```
243 Операция — """Get the last result of the specified test.

    Args:
        test_id: Fully qualified name of the test.

    Returns:
        True if successful, False if it failed, None if it hasn't been
        executed or is executing.
    """
252 Возвращает cls._test_results_by_id.get(test_id)
```

<a id="sym-2108906"></a>

## clear_last_test_results

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 255 · function

```
None clear_last_test_results(cls)
```

AST · строки 255–257

```
256 Операция — """Clear all stored test results."""
257 Вызывает cls._test_results_by_id.clear()
```

<a id="sym-2108907"></a>

## discover_and_run_tests

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 287 · function

```
tuple[Sequence[unittest.TestCase],Future[bool]] discover_and_run_tests( search_options: TestSearchOptions | None = None, run_options: TestRunOptions | None = None )
```

AST · строки 287–304

```
291 Операция — """Discover and run tests.

    Args:
        search_options: Options used to search for tests.
        run_options: Options used to run tests.

    Returns:
        (tests, result_future) tuple where tests is the sequence of tests that
        either have been executed or scheduled to be executed and result
        resolves to whether test execution has completed successfully.
    """
302 Записывает в tests значение discover_tests(search_options=search_options)
303 Записывает в result_future значение run_tests(tests, run_options=run_options)
304 Возвращает (tests, result_future)
```

<a id="sym-2108908"></a>

## run_tests

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 307 · function

```
Future[bool] run_tests( test_cases: Sequence[unittest.TestCase], run_options: TestRunOptions | None = None )
```

AST · строки 307–343

```
311 Операция — """Run tests.

    Args:
        test_cases: Test cases to run.
        run_options: Options used to run tests.

    Returns:
        Resolves to True if all tests complete successful, False otherwise.
    """
320 Записывает в run_options значение run_options or TestRunOptions()
321 Записывает в completion_aggregator значение ( _TestCompletionAggregator( test_cases, run_options.on_complete, run_options.on_all_complete ) )
327 Записывает в run_options_using_completion_aggregator значение replace( run_options, on_complete=completion_aggregator.on_complete, )
331 Если test_cases
332   Записывает в executor значение _get_or_create_executor()
333   Цикл — for test in test_cases
334     Вызывает executor.schedule( _run_test_async( test, run_options=run_options_using_completion_aggregator ) )
340   Вызывает executor.tick_if_on_tick_thread()
341 Иначе
342   Вызывает completion_aggregator.on_complete([], False)
343 Возвращает completion_aggregator.on_all_complete_future
```

<a id="sym-2108909"></a>

## clear_last_test_results

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 346 · function

```
None clear_last_test_results()
```

AST · строки 346–348

```
347 Операция — """Clear all stored test results."""
348 Вызывает _TestCompletionAggregator.clear_last_test_results()
```

<a id="sym-2108910"></a>

## get_last_test_result

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 351 · function

```
bool|None get_last_test_result(test_id: str)
```

AST · строки 351–361

```
352 Операция — """Get the last result of the specified test.

    Args:
        test_id: Fully qualified name of the test.

    Returns:
        True if successful, False if it failed, None if it hasn't been
        executed or is executing.
    """
361 Возвращает _TestCompletionAggregator.get_last_test_result(test_id)
```

<a id="sym-2108911"></a>

## __init__

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 394 · function

```
__init__(self, loop: AbstractEventLoop)
```

AST · строки 394–400

```
395 Операция — """Initialize the instance.

    Args:
        loop: Loop to run tests on.
    """
400 Записывает в self._loop значение loop
```

<a id="sym-2108912"></a>

## create_test_suite

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 402 · function

```
unittest.TestSuite create_test_suite(self, suite: unittest.TestSuite)
```

AST · строки 402–427

```
403 Операция — """Create a suite that runs test setup/teardown on an asyncio loop.

    Args:
        suite: Test suite to copy and modify.

    Returns:
        Test suite that runs setup/teardown on an asyncio loop.

    Raises:
        ValueError: If suite is not an instance of TestSuite. Subclasses of
            TestSuite are not supported.
    """
416 Если type(suite) is not unittest.TestSuite
417   Выбрасывает исключение — raise ValueError( f'{suite} is a subclass of TestSuite which is not supported' )
421 Записывает в new_suite значение unittest.TestSuite( [self.create_test(test) for test in _get_test_cases_from_suite(suite)] )
424 Вызывает CallableRunner.wrap_functions( self._loop, new_suite, self._TEST_SUITE_FUNCTIONS_TO_WRAP )
427 Возвращает new_suite
```

<a id="sym-2108913"></a>

## create_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 429 · function

```
unittest.TestCase create_test( self, test: unittest.TestCase | unittest.IsolatedAsyncioTestCase )
```

AST · строки 429–448

```
432 Операция — """Create a test that runs setup/teardown and tests on an asyncio loop.

    Args:
        test: Test to copy and modify.

    Returns:
        Test case that runs setup/teardown and tests on an asyncio loop.
    """
442 Записывает в test_class значение type(test)
443 Записывает в new_test значение test_class(methodName=test.id().rsplit('.', maxsplit=1)[-1])
444 Возвращает ( self._patch_async_test(new_test) if isinstance(new_test, unittest.IsolatedAsyncioTestCase) else self._patch_sync_test(new_test) )
```

<a id="sym-2108914"></a>

## _patch_sync_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 450 · function

```
unittest.TestCase _patch_sync_test(self, test: unittest.TestCase)
```

AST · строки 450–462

```
451 Операция — """Patch a synchronous test to run on the associated asyncio loop.

    Args:
        test: Test to patch.

    Returns:
        Patched test.
    """
459 Вызывает CallableRunner.wrap_functions( self._loop, test, self._SYNCHRONOUS_TEST_FUNCTIONS_TO_WRAP )
462 Возвращает test
```

<a id="sym-2108915"></a>

## _patch_async_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 464 · function

```
unittest.TestCase _patch_async_test( self, test: unittest.IsolatedAsyncioTestCase )
```

AST · строки 464–505

```
467 Операция — """Patch an asynchronous test to run on the associated asyncio loop.

    Args:
        test: Test to patch.

    Returns:
        Patched test.
    """
482 Вложенное определение — def _setup_asyncio_runner(
491 Вызывает setattr( test, # pylint: disable=protected-access unittest.IsolatedAsyncioTestCase ._setupAsyncioRunner.__name__, # type: ignore MethodType(_setup_asyncio_runner, test) )
500 Записывает в test._asyncioTestContext значение ContextLoopRunner( # type: ignore[attr-defined] # pylint: disable-next=protected-access test._asyncioTestContext, # type: ignore[attr-defined] self._loop, run_sync_on_loop )
505 Возвращает test
```

<a id="sym-2108916"></a>

## _patch_async_test::_setup_asyncio_runner

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 482 · function

```
None _patch_async_test::_setup_asyncio_runner( _self: unittest.IsolatedAsyncioTestCase )
```

AST · строки 482–489

```
485 Операция — """Use a different asyncio loop to run coroutines."""
487 Записывает в _self._asyncioRunner значение ( # type: ignore[attr-defined] PreconfiguredLoopRunner(self._loop) )
```

<a id="sym-2108917"></a>

## _clean_tracebacks

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 519 · function

```
TracebackType _clean_tracebacks( self, exctype: type[Exception] | None, value: Exception | None, tb: TracebackType | None, test: unittest.TestCase )
```

AST · строки 519–556

```
523 Операция — """Ignore stack frames associated with the CallableRunner.

    Args:
        exctype: Type of exception (ignored).
        value: Exception (ignored).
        tb: Traceback that is modified.
        test: Test case that threw the exception (ignored).

    Return:
        Modified traceback
    """
535 Обновляет filtered_tbs операцией : list[TracebackType] = с []
536 Записывает в in_callable_runner значение False
537 Цикл с условием — while tb
538   Записывает в module_filename значение realpath(tb.tb_frame.f_code.co_filename)
539   Если ( not in_callable_runner and module_filename == self._CALLABLE_RUNNER_FILENAME )
543     Записывает в in_callable_runner значение True
544   Иначе, если module_filename == self._TESTCASE_FILENAME
545     Записывает в in_callable_runner значение False
547   Если not in_callable_runner
548     Вызывает filtered_tbs.append(tb)
549   Записывает в tb значение tb.tb_next
551 Обновляет previous_tb операцией : TracebackType | None = с None
552 Цикл — for filtered_tb in reversed(filtered_tbs)
553   Записывает в filtered_tb.tb_next значение previous_tb
554   Записывает в previous_tb значение filtered_tb
555 Записывает в tb значение filtered_tbs[0] if filtered_tbs else None
556 Возвращает super()._clean_tracebacks(exctype, value, tb, test)
```

<a id="sym-2108918"></a>

## _run_suite_on_asyncio_loop

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 559 · function

```
bool _run_suite_on_asyncio_loop( test_suite: unittest.TestSuite, run_options: SingleTestRunOptions, loop: AbstractEventLoop )
```

AST · строки 559–605

```
564 Операция — """Run a test suite on an asyncio loop.

    Args:
        test_suite: Suite to run on an asyncio loop.
        run_options: Options used to run the test suite.
        loop: Loop to run suite on.

    Returns:
        True if the test(s) passed, False otherwise.
    """
574 Записывает в test_cases значение _get_test_cases_from_suite(test_suite)
575 Записывает в test_suite_that_runs_cases_on_asyncio_loop значение ( _TestOnAsyncioLoopFactory(loop).create_test_suite( test_suite ) )
580 Записывает в test_runner значение unittest.TextTestRunner( verbosity=run_options.verbosity, stream=run_options.output_stream, buffer=True, # pylint: disable-next=unnecessary-lambda resultclass=lambda *args: _TestResult(*args) # type: ignore )
586 Записывает в test_result значение test_runner.run(test_suite_that_runs_cases_on_asyncio_loop)
590 Записывает в successful значение test_result.wasSuccessful()
591 Если not successful
592   Вызывает run_options.error_stream.write( ''.join([ *[ f'{error_testcase}: {error_exc}\n' for error_testcase, error_exc in test_result.errors ], *[ f'{failure_testcase}: {failure_exc}\n' for failure_testcase, failure_exc in test_result.failures ] ]) )
604 Вызывает run_options.on_complete(test_cases, successful)
605 Возвращает successful
```

<a id="sym-2108919"></a>

## run_test

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 608 · function

```
Future[bool] run_test( test: unittest.TestSuite | unittest.TestCase, run_options: SingleTestRunOptions | None = None, )
```

AST · строки 608–639

```
612 Операция — """Run a test with output that plays nicely with Unreal Automated tests.

    Args:
        test: Test case or suite to execute.
        run_options: Options used to run the test.

    Returns:
        Resolves to True if the test(s) passed, False otherwise.
    """
621 Записывает в run_options значение run_options or SingleTestRunOptions()
624 Записывает в test_suite значение ( test if isinstance(test, unittest.TestSuite) else unittest.TestSuite([test]) )
629 Записывает в loop значение _get_or_create_executor().loop
630 Записывает в thread_pool значение ThreadPoolExecutor(max_workers=1)
632 Вложенное определение — def _run() -> bool:
639 Возвращает thread_pool.submit(_run)
```

<a id="sym-2108920"></a>

## run_test::_run

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 632 · function

```
bool run_test::_run()
```

AST · строки 632–637

```
633 Операция — """Runs a suite on a thread pool and shut down the pool."""
634 Защищённый блок — try
635   Возвращает _run_suite_on_asyncio_loop(test_suite, run_options, loop)
636 finally
637   Вызывает thread_pool.shutdown(wait=False)
```

<a id="sym-2108921"></a>

## _run_test_async

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tests/unittest_runner.py, строка 642 · function

```
None _run_test_async( test: unittest.TestSuite | unittest.TestCase, run_options: SingleTestRunOptions | None = None, )
```

AST · строки 642–656

```
646 Операция — """Run a test with output that plays nicely with Unreal Automated tests.

    Args:
        test: Test case or suite to execute.
        run_options: Options used to run the test.
    """
654 Записывает в future_result значение run_test(test, run_options=run_options)
655 Цикл с условием — while not future_result.done()
656   Операция — await sleep(0.0)
```

<a id="sym-2108922"></a>

## tool_raising_exceptions

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tool_call_impl.py, строка 25 · function

```
Generator[None,None,None] tool_raising_exceptions()
```

AST · строки 25–56

```
26 Операция — """Context manager to temporarily enable exception raising in tool calls.

    When used, exceptions in tool calls will be raised normally instead of being
    converted to script errors. This is useful for testing and debugging.

    Example:
        with tool_raising_exceptions():
            # Exceptions will be raised here
            some_toolset.some_tool()

    Note: the ufunction decorator wraps all raised exceptions in RuntimeError,
    so tests must do something like this:

        def tool_that_raises_ValueError():
            ...

        with tool_raising_exceptions():
            with self.assertRaisesRegex(RuntimeError, 'ValueError'):
                tool_that_raises_ValueError()

    or
        with tool_raising_exceptions():
            with self.assertRaises(RuntimeError) as context:
                tool_that_raises_ValueError()
            self.assertIn('ValueError: ', str(context.exception))
    """
52 Записывает в token значение _tool_raise_exceptions.set(True)
53 Защищённый блок — try
54   Передаёт управление итератору — yield
55 finally
56   Вызывает _tool_raise_exceptions.reset(token)
```

<a id="sym-2108923"></a>

## _python_to_unreal_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tool_call_impl.py, строка 63 · function

```
Any _python_to_unreal_type(annotation: Any)
```

AST · строки 63–116

```
64 Операция — """Converts typing annotation types into the types that Unreal expects.

    Most types pass straight through but containers are transformed accordingly.
    """
69 Записывает в origin значение get_origin(annotation)
70 Записывает в args значение get_args(annotation)
72 Записывает в optional значение False
73 Если origin is UnionType and NoneType in args
74   Операция — assert len(args) == 2, 'Optional params can only contain None and one other type.'
75   Записывает в optional значение True
76   Записывает в temp_args значение list(args)
77   Вызывает temp_args.remove(NoneType)
78   Записывает в annotation значение temp_args[0]
79   Записывает в origin значение get_origin(annotation)
80   Записывает в args значение get_args(annotation)
82 Вложенное определение — def check_args(args: Sequence[Any], num_required: int):
93 Записывает в unreal значение get_unreal_module()
94 Если origin
95   Операция — match origin: case _islist if origin is list: check_args(args, 1) annotation = unreal.Array(args[0]) case _isdict if origin is dict: check_args(args, 2) # Schema generator only supports dicts with string keys. if not args[0] is str: raise ToolCallMissingAnnotation( f'Type {annotation}: only string keys supported for dict') annotation = unreal.Map(args[0], args[1]) case _isset if origin is set: check_args(args, 1) annotation = unreal.Set(args[0])
109 Иначе
112   Если annotation is list or annotation is dict or annotation is set
113     Выбрасывает исключение — raise ToolCallMissingAnnotation( f'Type {annotation}: missing specification for contained type.')
116 Возвращает (annotation, None) if optional else annotation
```

<a id="sym-2108924"></a>

## _python_to_unreal_type::check_args

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tool_call_impl.py, строка 82 · function

```
_python_to_unreal_type::check_args(args: Sequence[Any], num_required: int)
```

AST · строки 82–91

```
83 Операция — """Raise ToolCallMissingAnnotation if number of args is less than
    required, or one of the required args is None or not a type."""
85 Если not args or len(args) < num_required
86   Выбрасывает исключение — raise ToolCallMissingAnnotation( f'Type {annotation}: missing types for {origin}')
88 Цикл — for arg in args[:num_required]
89   Если not (arg and isinstance(arg, type))
90     Выбрасывает исключение — raise ToolCallMissingAnnotation( f'Type {annotation}: missing types for {origin}')
```

<a id="sym-2108925"></a>

## _get_signature

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tool_call_impl.py, строка 119 · function

```
tuple[list[type],type|None] _get_signature(func: Callable[..., Any])
```

AST · строки 119–134

```
120 Операция — """Inspect function's signature and return param and return value type."""
121 Записывает в signature значение inspect.signature(func, eval_str=True)
122 Обновляет params операцией : list[type] = с []
123 Цикл — for param_name, param in signature.parameters.items()
124   Если param_name != 'self'
125     Если param.annotation is param.empty
126       Выбрасывает исключение — raise ToolCallMissingAnnotation( f'Tool call {func.__name__}: param {param_name} has no annotation')
128     Вызывает params.append(_python_to_unreal_type(param.annotation))
130 Обновляет return_type операцией : type | None = с None
131 Записывает в return_type значение signature.return_annotation
132 Если return_type
133   Записывает в return_type значение _python_to_unreal_type(return_type)
134 Возвращает (params, return_type)
```

<a id="sym-2108926"></a>

## _get_default_value_for_type

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tool_call_impl.py, строка 137 · function

```
object|None _get_default_value_for_type(in_type_or_static_class : type | None)
```

AST · строки 137–160

```
138 Операция — """Return default value for type."""
139 Записывает в unreal значение get_unreal_module()
141 Если in_type_or_static_class is None
142   Возвращает None
144 Если isinstance( in_type_or_static_class, (unreal.Array, unreal.Map, unreal.Set) )
148   Возвращает in_type_or_static_class
150 Если (isinstance(in_type_or_static_class, tuple) and len(in_type_or_static_class) == 2 and in_type_or_static_class[1] is None)
153   Возвращает None
154 Операция — assert isinstance(in_type_or_static_class, type), ( f'Expected a type, got: {in_type_or_static_class!r}')
157 Если issubclass(in_type_or_static_class, (unreal.Object, unreal.Class))
158   Возвращает None
160 Возвращает in_type_or_static_class()
```

<a id="sym-2108927"></a>

## tool_call

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tool_call_impl.py, строка 163 · function

```
tool_call(func: Callable[..., Any])
```

AST · строки 163–210

```
164 Операция — """Decorator to wrap and declare a toolset method as a tool.

    Used to mark a method as a tool (UFunction) suitable for calling from an AI
    agent.  Tool method params and return types must be annotated.

    Note: Tool calls must be static methods.

    Note: Python exceptions in the tool method are caught and raised as script
    errors so the toolset registry can treat them as errors from the tool.
    Script error events however are not broadcast outside of the game thread, so
    tools *must* be called from the game thread in order to properly get errors
    detected.

    Args:
        func: Method to mark as a tool.

    Returns:
        The generated UFunction.

    Raises:
        ToolCallMissingAnnotation: if any params or return type are missing
    annotations that would cause the unreal.ufunction decorator to fail.
    """
187 Записывает в unreal значение get_unreal_module()
188 Записывает в params, return_type значение _get_signature(func)
190 Операция — @wraps(func) def _wrapped_func(*args: Any, **kwargs: Any): try: return func(*args, **kwargs) except Exception as e: # pylint: disable=broad-exception-caught if _tool_raise_exceptions.get(): # Note: ufunction wraps all exceptions as RuntimeError raise unreal.SystemLibrary.raise_script_error(f'{str(e)}') return _get_default_value_for_type(return_type)
204 Записывает в _wrapped_func.__signature__ значение inspect.signature(func)
206 Записывает в ufunction значение unreal.ufunction( static=True, params=params, ret=return_type, meta={'AICallable' : ''} )
209 Операция — assert callable(ufunction)
210 Возвращает ufunction(_wrapped_func)
```

<a id="sym-2108928"></a>

## tool_call::_wrapped_func

Plugins/Experimental/ToolsetRegistry/Content/Python/toolset_registry/tool_call_impl.py, строка 191 · function

```
tool_call::_wrapped_func(*args: Any, **kwargs: Any)
```

AST · строки 191–199

```
192 Защищённый блок — try
193   Возвращает func(*args, **kwargs)
194   Обработчик исключения — except Exception as e: # pylint: disable=broad-exception-caught
195     Если _tool_raise_exceptions.get()
197       Выбрасывает исключение — raise
198     Вызывает unreal.SystemLibrary.raise_script_error(f'{str(e)}')
199     Возвращает _get_default_value_for_type(return_type)
```

<a id="sym-2108929"></a>

## _create_behavior_tree

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 13 · function

```
unreal.BehaviorTree _create_behavior_tree(folder: str, name: str)
```

AST · строки 13–19

```
14 Операция — """Creates a BehaviorTree asset using UBehaviorTreeFactory."""
15 Записывает в factory значение unreal.BehaviorTreeFactory()
16 Записывает в asset значение unreal.AssetToolsHelpers.get_asset_tools().create_asset( name, folder, unreal.BehaviorTree.static_class(), factory)
18 Операция — assert isinstance(asset, unreal.BehaviorTree), f'Could not create BehaviorTree {name}'
19 Возвращает asset
```

<a id="sym-2108930"></a>

## _find_populated_behavior_tree

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 22 · function

```
Optional[unreal.BehaviorTree] _find_populated_behavior_tree()
```

AST · строки 22–31

```
23 Операция — """Finds a BehaviorTree with a root node via asset registry."""
24 Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
25 Записывает в assets значение list(registry.get_assets_by_class( unreal.TopLevelAssetPath('/Script/AIModule', 'BehaviorTree')))
27 Цикл — for asset_data in assets
28   Записывает в bt значение asset_data.get_asset()
29   Если isinstance(bt, unreal.BehaviorTree) and bt.root_node is not None
30     Возвращает bt
31 Возвращает None
```

<a id="sym-2108931"></a>

## setUp

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 37 · function

```
setUp(self)
```

AST · строки 37–41

```
38 Вызывает super().setUp()
39 Записывает в self._stack значение ExitStack()
40 Записывает в folder значение self._stack.enter_context(create_temp_folder())
41 Записывает в self._bt значение _create_behavior_tree(folder, 'TestBT')
```

<a id="sym-2108932"></a>

## tearDown

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 43 · function

```
tearDown(self)
```

AST · строки 43–46

```
44 Записывает в self._bt значение None
45 Вызывает self._stack.close()
46 Вызывает super().tearDown()
```

<a id="sym-2108933"></a>

## test_list_nodes_empty

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 48 · function

```
test_list_nodes_empty(self)
```

AST · строки 48–50

```
49 Операция — """Empty BT has no nodes."""
50 Вызывает self.assertEqual(len(BehaviorTreeTools.list_nodes(self._bt)), 0)
```

<a id="sym-2108934"></a>

## test_get_node_depths_empty

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 52 · function

```
test_get_node_depths_empty(self)
```

AST · строки 52–54

```
53 Операция — """Empty BT has no depths."""
54 Вызывает self.assertEqual(len(BehaviorTreeTools.get_node_depths(self._bt)), 0)
```

<a id="sym-2108935"></a>

## test_get_blackboard_empty

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 56 · function

```
test_get_blackboard_empty(self)
```

AST · строки 56–58

```
57 Операция — """Empty BT has no blackboard."""
58 Вызывает self.assertIsNone(BehaviorTreeTools.get_blackboard(self._bt))
```

<a id="sym-2108936"></a>

## test_get_root_decorators_empty

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 60 · function

```
test_get_root_decorators_empty(self)
```

AST · строки 60–62

```
61 Операция — """Empty BT has no root decorators."""
62 Вызывает self.assertEqual(len(BehaviorTreeTools.get_root_decorators(self._bt)), 0)
```

<a id="sym-2108937"></a>

## setUpClass

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 69 · function

```
setUpClass(cls)
```

AST · строки 69–70

```
70 Записывает в cls._bt значение _find_populated_behavior_tree()
```

<a id="sym-2108938"></a>

## _require_asset

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 72 · function

```
_require_asset(self)
```

AST · строки 72–74

```
73 Если self._bt is None
74   Вызывает self.fail('No populated BehaviorTree asset found in the asset registry.')
```

<a id="sym-2108939"></a>

## test_list_nodes_has_root

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 76 · function

```
test_list_nodes_has_root(self)
```

AST · строки 76–83

```
77 Операция — """Root composite is the first non-decorator node in the list."""
78 Вызывает self._require_asset()
79 Записывает в nodes значение BehaviorTreeTools.list_nodes(self._bt)
80 Вызывает self.assertGreater(len(nodes), 0)
81 Записывает в root_decorators значение BehaviorTreeTools.get_root_decorators(self._bt)
82 Записывает в first_composite_index значение len(root_decorators)
83 Вызывает self.assertEqual(nodes[first_composite_index], self._bt.root_node)
```

<a id="sym-2108940"></a>

## test_get_node_depths_root_at_zero

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 85 · function

```
test_get_node_depths_root_at_zero(self)
```

AST · строки 85–94

```
86 Операция — """Root composite is at depth 0 and all depths are non-negative."""
87 Вызывает self._require_asset()
88 Записывает в nodes значение BehaviorTreeTools.list_nodes(self._bt)
89 Записывает в depths значение BehaviorTreeTools.get_node_depths(self._bt)
90 Вызывает self.assertEqual(len(nodes), len(depths))
91 Записывает в root_decorators значение BehaviorTreeTools.get_root_decorators(self._bt)
92 Вызывает self.assertEqual(depths[len(root_decorators)], 0)
93 Цикл — for depth in depths
94   Вызывает self.assertGreaterEqual(depth, 0)
```

<a id="sym-2108941"></a>

## test_get_node_depth_matches_depths

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 96 · function

```
test_get_node_depth_matches_depths(self)
```

AST · строки 96–103

```
97 Операция — """get_node_depth returns same value as get_node_depths at each index."""
98 Вызывает self._require_asset()
99 Записывает в depths значение BehaviorTreeTools.get_node_depths(self._bt)
100 Цикл — for index in range(min(len(depths), 5))
101   Вызывает self.assertEqual( BehaviorTreeTools.get_node_depth(self._bt, index), depths[index])
```

<a id="sym-2108942"></a>

## test_get_blackboard_populated

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 105 · function

```
test_get_blackboard_populated(self)
```

AST · строки 105–110

```
106 Операция — """Populated BT returns a BlackboardData if one is assigned."""
107 Вызывает self._require_asset()
108 Записывает в bb значение BehaviorTreeTools.get_blackboard(self._bt)
109 Если bb is not None
110   Вызывает self.assertIsInstance(bb, unreal.BlackboardData)
```

<a id="sym-2108943"></a>

## test_get_children_matches_composite_children

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 112 · function

```
test_get_children_matches_composite_children(self)
```

AST · строки 112–122

```
113 Операция — """get_children returns the same nodes as the composite's children struct."""
114 Вызывает self._require_asset()
115 Записывает в root значение self._bt.root_node
116 Записывает в children значение BehaviorTreeTools.get_children(root)
117 Записывает в expected значение []
118 Цикл — for child_struct in root.children
119   Записывает в node значение child_struct.child_composite or child_struct.child_task
120   Если node is not None
121     Вызывает expected.append(node)
122 Вызывает self.assertEqual(children, expected)
```

<a id="sym-2108944"></a>

## test_get_subtree_on_run_behavior

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 124 · function

```
test_get_subtree_on_run_behavior(self)
```

AST · строки 124–138

```
125 Операция — """get_subtree returns a BehaviorTree for RunBehavior tasks."""
126 Вызывает self._require_asset()
127 Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
128 Записывает в bt_assets значение list(registry.get_assets_by_class( unreal.TopLevelAssetPath('/Script/AIModule', 'BehaviorTree')))
130 Цикл — for asset_data in bt_assets
131   Записывает в bt значение asset_data.get_asset()
132   Цикл — for node in BehaviorTreeTools.list_nodes(bt)
133     Если not hasattr(node, 'behavior_asset') and not hasattr(node, 'default_behavior_asset')
134       Переходит к следующей итерации — continue
135     Записывает в subtree значение BehaviorTreeTools.get_subtree(node)
136     Вызывает self.assertIsInstance(subtree, unreal.BehaviorTree)
137     Завершает вызов без значения
138 Вызывает self.fail('No RunBehavior task with exposed behavior_asset found in any BT.')
```

<a id="sym-2108945"></a>

## test_direct_property_access

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/tests/test_behavior_tree.py, строка 140 · function

```
test_direct_property_access(self)
```

AST · строки 140–146

```
141 Операция — """BT root_node is accessible and has children."""
142 Вызывает self._require_asset()
143 Записывает в root значение self._bt.root_node
144 Вызывает self.assertIsNotNone(root)
145 Вызывает self.assertIsInstance(root, unreal.BTCompositeNode)
146 Вызывает self.assertGreater(len(list(root.children)), 0)
```

<a id="sym-2108946"></a>

## _collect_all_nodes

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 13 · function

```
None _collect_all_nodes(composite: unreal.BTCompositeNode, depth: int, nodes: list, depths: list)
```

AST · строки 13–31

```
14 Операция — """Recursively collects all node UObjects and their depths."""
15 Вызывает nodes.append(composite)
16 Вызывает depths.append(depth)
17 Цикл — for service in composite.services
18   Вызывает nodes.append(service)
19   Вызывает depths.append(depth + 1)
20 Цикл — for child in composite.children
21   Цикл — for decorator in child.decorators
22     Вызывает nodes.append(decorator)
23     Вызывает depths.append(depth + 1)
24   Записывает в node значение child.child_composite or child.child_task
25   Если node is None
26     Переходит к следующей итерации — continue
27   Если isinstance(node, unreal.BTCompositeNode)
28     Вызывает BehaviorTreeTools._collect_all_nodes(node, depth + 1, nodes, depths)
29   Иначе
30     Вызывает nodes.append(node)
31     Вызывает depths.append(depth + 1)
```

<a id="sym-2108947"></a>

## _build_node_list

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 34 · function

```
tuple _build_node_list(behavior_tree: unreal.BehaviorTree)
```

AST · строки 34–45

```
35 Операция — """Returns (nodes, depths) for a BT."""
36 Записывает в nodes значение []
37 Записывает в depths значение []
38 Записывает в root значение behavior_tree.root_node
39 Если root is None
40   Возвращает nodes, depths
41 Цикл — for dec in behavior_tree.root_decorators
42   Вызывает nodes.append(dec)
43   Вызывает depths.append(0)
44 Вызывает BehaviorTreeTools._collect_all_nodes(root, 0, nodes, depths)
45 Возвращает nodes, depths
```

<a id="sym-2108948"></a>

## get_blackboard

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 49 · function

```
unreal.BlackboardData get_blackboard(behavior_tree: unreal.BehaviorTree)
```

AST · строки 49–57

```
50 Операция — """Returns the blackboard asset for this behavior tree.

    Args:
        behavior_tree: The BehaviorTree asset to query.
    Returns:
        The BlackboardData asset.
    """
57 Возвращает behavior_tree.get_blackboard_asset()
```

<a id="sym-2108949"></a>

## get_root_decorators

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 61 · function

```
list[unreal.BTDecorator] get_root_decorators(behavior_tree: unreal.BehaviorTree)
```

AST · строки 61–69

```
62 Операция — """Returns root-level decorators on this tree.

    Args:
        behavior_tree: The BehaviorTree asset to query.
    Returns:
        A list of BTDecorator UObjects.
    """
69 Возвращает list(behavior_tree.root_decorators)
```

<a id="sym-2108950"></a>

## list_nodes

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 73 · function

```
list[unreal.BTNode] list_nodes(behavior_tree: unreal.BehaviorTree)
```

AST · строки 73–85

```
74 Операция — """Returns a flat list of all node UObjects in tree order.

    Order: root decorators, then DFS (composite, services,
    per-child decorators, child node).

    Args:
        behavior_tree: The BehaviorTree asset to inspect.
    Returns:
        A list of BTNode UObjects.
    """
84 Записывает в nodes, _ значение BehaviorTreeTools._build_node_list(behavior_tree)
85 Возвращает nodes
```

<a id="sym-2108951"></a>

## get_node_depth

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 89 · function

```
int get_node_depth(behavior_tree: unreal.BehaviorTree, node_index: int)
```

AST · строки 89–102

```
90 Операция — """Returns the tree depth of a node by its list_nodes index.

    Args:
        behavior_tree: The BehaviorTree asset.
        node_index: Zero-based index into list_nodes output.
    Returns:
        The tree depth (0 = root level).
    """
98 Записывает в _, depths значение BehaviorTreeTools._build_node_list(behavior_tree)
99 Если not (0 <= node_index < len(depths))
100   Выбрасывает исключение — raise IndexError( f'node_index {node_index} out of range [0, {len(depths)}).')
102 Возвращает depths[node_index]
```

<a id="sym-2108952"></a>

## get_node_depths

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 106 · function

```
list[int] get_node_depths(behavior_tree: unreal.BehaviorTree)
```

AST · строки 106–115

```
107 Операция — """Returns tree depths for all nodes, matching list_nodes order.

    Args:
        behavior_tree: The BehaviorTree asset.
    Returns:
        A list of depth integers.
    """
114 Записывает в _, depths значение BehaviorTreeTools._build_node_list(behavior_tree)
115 Возвращает depths
```

<a id="sym-2108953"></a>

## get_children

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 119 · function

```
list[unreal.BTNode] get_children(composite: unreal.BTCompositeNode)
```

AST · строки 119–132

```
120 Операция — """Returns direct child nodes of a composite node.

    Args:
        composite: A BTCompositeNode (Selector, Sequence, etc.).
    Returns:
        A list of child BTNode UObjects.
    """
127 Записывает в result значение []
128 Цикл — for child in composite.children
129   Записывает в node значение child.child_composite or child.child_task
130   Если node is not None
131     Вызывает result.append(node)
132 Возвращает result
```

<a id="sym-2108954"></a>

## get_subtree

Plugins/Experimental/Toolsets/AIModuleToolset/Content/Python/aimodule_toolset/toolsets/behavior_tree.py, строка 136 · function

```
unreal.BehaviorTree get_subtree(node: unreal.BTNode)
```

AST · строки 136–150

```
137 Операция — """Returns the sub-BT asset referenced by a RunBehavior task.

    Args:
        node: Any BTNode. Only RunBehavior tasks have a subtree.
    Returns:
        The referenced BehaviorTree asset.
    Raises:
        ValueError: If the node does not reference a subtree.
    """
146 Если hasattr(node, 'behavior_asset') and node.behavior_asset is not None
147   Возвращает node.behavior_asset
148 Если hasattr(node, 'default_behavior_asset') and node.default_behavior_asset is not None
149   Возвращает node.default_behavior_asset
150 Выбрасывает исключение — raise ValueError(f'{node.get_name()} does not reference a subtree.')
```

<a id="sym-2108955"></a>

## first_loadable_asset

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 18 · function

```
first_loadable_asset(candidates)
```

AST · строки 18–37

```
19 Операция — """Return the first candidate path that resolves to an asset, else None.

    unreal.load_asset may raise if the path's content root isn't mounted
    (e.g. '/InternalDev/' in a stock test environment), so each call is
    guarded. Useful for tests that want to work across multiple projects
    with different content layouts.

    Call this lazily from setUp/setUpClass rather than caching the result
    at module import time: Python test modules can be imported before
    the asset registry has finished scanning every content root, so a
    path that is unresolved at import may resolve later.
    """
31 Цикл — for path in candidates
32   Защищённый блок — try
33     Если unreal.load_asset(path) is not None
34       Возвращает path
35     Обработчик исключения — except Exception
36       Переходит к следующей итерации — continue
37 Возвращает None
```

<a id="sym-2108956"></a>

## resolve_mannequin_mesh_path

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 51 · function

```
resolve_mannequin_mesh_path()
```

AST · строки 51–57

```
52 Операция — """Return the first mannequin mesh path that loads, else None.

    Resolved lazily so it is safe to call even before the asset registry
    has fully scanned all content roots.
    """
57 Возвращает first_loadable_asset(MANNEQUIN_MESH_CANDIDATES)
```

<a id="sym-2108957"></a>

## _release_viewport_actor_lock

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 60 · function

```
_release_viewport_actor_lock()
```

AST · строки 60–80

```
61 Операция — """Clear any viewport pilot or camera-cut lock.

    A spawnable created by a sibling test (e.g. test_create_camera) can
    pilot the viewport. When the spawnable is then destroyed by
    close_level_sequence, the viewport's FTypedElementHandle is left
    dangling, and the next FLevelEditorViewportClient::Tick asserts in
    UTypedElementRegistry.
    """
69 Защищённый блок — try
70   Записывает в level_editor значение unreal.get_editor_subsystem(unreal.LevelEditorSubsystem)
71   Если level_editor is not None
72     Вызывает level_editor.eject_pilot_level_actor()
73   Обработчик исключения — except Exception
74     Операция — pass
75 Защищённый блок — try
76   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_lock_camera_cut_to_viewport( False )
79   Обработчик исключения — except Exception
80     Операция — pass
```

<a id="sym-2108958"></a>

## setUp

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 86 · function

```
setUp(self)
```

AST · строки 86–130

```
87 Вызывает super().setUp()
89 Записывает в self._stack значение None
90 Записывает в self._test_folder значение None
91 Записывает в self.sequence значение None
92 Записывает в self.actor значение None
93 Записывает в self.binding значение None
97 Записывает в mesh_path значение resolve_mannequin_mesh_path()
98 Если mesh_path is None
99   Вызывает self.skipTest( 'No skeletal mesh available from candidates: ' + ', '.join(MANNEQUIN_MESH_CANDIDATES) )
103 Записывает в mesh значение unreal.load_asset(mesh_path)
104 Если mesh is None
105   Вызывает self.skipTest(f'Mannequin mesh failed to load at {mesh_path}')
107 Записывает в self._stack значение ExitStack()
108 Записывает в self._test_folder значение self._stack.enter_context(create_temp_folder())
110 Записывает в self.sequence значение SequencerTools.create_level_sequence( self._test_folder, 'TestSequence' )
113 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.open_level_sequence( self.sequence )
116 Вызывает SequencerTools.set_playback_range(self.sequence, 0, 120)
118 Записывает в self.actor значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.SkeletalMeshActor, unreal.Vector(0, 0, 0), unreal.Rotator(0, 0, 0), )
123 Записывает в skel_comp значение self.actor.get_editor_property('skeletal_mesh_component')
124 Вызывает skel_comp.set_skeletal_mesh_asset(mesh)
126 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
129 Записывает в bindings значение subsystem.add_actors([self.actor])
130 Записывает в self.binding значение bindings[0]
```

<a id="sym-2108959"></a>

## tearDown

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 132 · function

```
None tearDown(self)
```

AST · строки 132–160

```
135 Вызывает _release_viewport_actor_lock()
138 Защищённый блок — try
139   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.empty_selection()
140   Обработчик исключения — except Exception
141     Операция — pass
142 Защищённый блок — try
143   Записывает в editor_actor_sub значение unreal.get_editor_subsystem( unreal.EditorActorSubsystem )
146   Вызывает editor_actor_sub.clear_actor_selection_set()
147   Обработчик исключения — except Exception
148     Операция — pass
149 Защищённый блок — try
150   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.close_level_sequence()
151   Обработчик исключения — except Exception
152     Операция — pass
153 Если self.actor
154   Вызывает self.actor.destroy_actor()
155 Записывает в self.sequence значение None
156 Записывает в self.binding значение None
157 Записывает в self.actor значение None
158 Если self._stack is not None
159   Вызывает self._stack.close()
160 Вызывает super().tearDown()
```

<a id="sym-2108960"></a>

## _make_track_and_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 162 · function

```
_make_track_and_section(self)
```

AST · строки 162–168

```
163 Операция — """Helper: add a visibility track with one section and return both."""
164 Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneVisibilityTrack.static_class() )
167 Записывает в section значение SequencerTools.add_section(track)
168 Возвращает track, section
```

<a id="sym-2108961"></a>

## _make_transform_section

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 170 · function

```
_make_transform_section(self)
```

AST · строки 170–194

```
171 Операция — """Helper: get (or create) a 3D transform track with one section.

    ``add_actors`` automatically creates a transform track on the
    binding, so we reuse it instead of adding a duplicate (a second
    transform track on the same binding cannot accept keys because
    the property binding is already claimed by the first track).
    """
178 Записывает в existing значение SequencerTools.find_tracks_by_type( self.binding, unreal.MovieScene3DTransformTrack.static_class() )
181 Если existing
182   Записывает в track значение existing[0]
183   Записывает в sections значение SequencerTools.get_sections(track)
184   Если sections
185     Записывает в section значение sections[0]
186   Иначе
187     Записывает в section значение SequencerTools.add_section(track)
188 Иначе
189   Записывает в track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieScene3DTransformTrack.static_class() )
192   Записывает в section значение SequencerTools.add_section(track)
193 Вызывает SequencerTools.set_section_range(section, 0, 120)
194 Возвращает track, section
```

<a id="sym-2108962"></a>

## _get_outliner_root_and_children

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/_sequencer_test_base.py, строка 196 · function

```
_get_outliner_root_and_children(self)
```

AST · строки 196–207

```
197 Операция — """Helper: get outliner root node and its children."""
198 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
201 Записывает в scripting_layer значение subsystem.get_scripting_layer()
202 Записывает в outliner значение scripting_layer.get_outliner()
203 Записывает в root значение outliner.get_root_node()
204 Если not root
205   Вызывает self.skipTest('No outliner root node available')
206 Записывает в children значение list(outliner.get_children(root))
207 Возвращает root, children, outliner
```

<a id="sym-2108963"></a>

## setUp

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 15 · function

```
setUp(self)
```

AST · строки 15–19

```
16 Вызывает super().setUp()
17 Записывает в self._stack значение ExitStack()
18 Записывает в test_folder значение self._stack.enter_context(create_temp_folder())
19 Записывает в self.control_rig значение ControlRigTools.create(f'{test_folder}TestControlRig')
```

<a id="sym-2108964"></a>

## tearDown

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 21 · function

```
None tearDown(self)
```

AST · строки 21–24

```
22 Записывает в self.control_rig значение None
23 Вызывает self._stack.close()
24 Вызывает super().tearDown()
```

<a id="sym-2108965"></a>

## test_create

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 26 · function

```
test_create(self)
```

AST · строки 26–28

```
27 Операция — """Ensures that we can create a Control Rig asset."""
28 Вызывает self.assertIsInstance(self.control_rig, unreal.ControlRigBlueprint)
```

<a id="sym-2108966"></a>

## test_get_forward_solve_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 30 · function

```
test_get_forward_solve_graph(self)
```

AST · строки 30–33

```
31 Операция — """Ensures that we can get the forward solve graph."""
32 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
33 Вызывает self.assertIsInstance(graph, unreal.RigVMGraph)
```

<a id="sym-2108967"></a>

## test_list_graphs

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 35 · function

```
test_list_graphs(self)
```

AST · строки 35–38

```
36 Операция — """Ensures that we can list all graphs in a Control Rig."""
37 Записывает в graphs значение ControlRigTools.list_graphs(self.control_rig)
38 Вызывает self.assertGreaterEqual(len(graphs), 1)
```

<a id="sym-2108968"></a>

## test_add_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 40 · function

```
test_add_graph(self)
```

AST · строки 40–43

```
41 Операция — """Ensures that we can add a new graph."""
42 Записывает в graph значение ControlRigTools.add_graph(self.control_rig, 'TestGraph')
43 Вызывает self.assertIsInstance(graph, unreal.RigVMGraph)
```

<a id="sym-2108969"></a>

## test_get_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 45 · function

```
test_get_graph(self)
```

AST · строки 45–48

```
46 Операция — """Ensures that we can get a graph by name."""
47 Записывает в graph значение ControlRigTools.get_graph(self.control_rig, 'RigVMModel')
48 Вызывает self.assertIsInstance(graph, unreal.RigVMGraph)
```

<a id="sym-2108970"></a>

## test_get_graph_not_found

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 50 · function

```
test_get_graph_not_found(self)
```

AST · строки 50–53

```
51 Операция — """Ensures that getting a non-existent graph returns None."""
52 Записывает в result значение ControlRigTools.get_graph(self.control_rig, 'NonExistentGraph')
53 Вызывает self.assertIsNone(result)
```

<a id="sym-2108971"></a>

## test_add_backward_solve_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 55 · function

```
test_add_backward_solve_graph(self)
```

AST · строки 55–59

```
56 Операция — """Ensures that we can add a backward solve graph with InverseExecution event."""
57 Записывает в graph значение ControlRigTools.add_backward_solve_graph(self.control_rig)
58 Вызывает self.assertIsInstance(graph, unreal.RigVMGraph)
59 Вызывает self.assertTrue(self._graph_has_event_node(graph, 'RigUnit_InverseExecution'))
```

<a id="sym-2108972"></a>

## test_add_interaction_graph

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 61 · function

```
test_add_interaction_graph(self)
```

AST · строки 61–65

```
62 Операция — """Ensures that we can add an interaction graph with InteractionExecution event."""
63 Записывает в graph значение ControlRigTools.add_interaction_graph(self.control_rig)
64 Вызывает self.assertIsInstance(graph, unreal.RigVMGraph)
65 Вызывает self.assertTrue(self._graph_has_event_node(graph, 'RigUnit_InteractionExecution'))
```

<a id="sym-2108973"></a>

## test_add_event_graph_rejects_forward_solve

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 67 · function

```
test_add_event_graph_rejects_forward_solve(self)
```

AST · строки 67–71

```
68 Операция — """Ensures that add_event_graph rejects FORWARD_SOLVE event type."""
70 Записывает в result значение ControlRigTools.add_event_graph(self.control_rig, EventType.FORWARD_SOLVE)
71 Вызывает self.assertIsNone(result)
```

<a id="sym-2108974"></a>

## test_create_node

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 73 · function

```
test_create_node(self)
```

AST · строки 73–77

```
74 Операция — """Ensures that we can create a node in a graph."""
75 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
76 Записывает в node значение ControlRigTools.create_node(self.control_rig, graph, 'RigUnit_GetTransform')
77 Вызывает self.assertIsInstance(node, unreal.RigVMNode)
```

<a id="sym-2108975"></a>

## test_create_node_with_full_path

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 79 · function

```
test_create_node_with_full_path(self)
```

AST · строки 79–84

```
80 Операция — """Ensures that we can create a node using full struct path."""
81 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
82 Записывает в node значение ControlRigTools.create_node( self.control_rig, graph, '/Script/ControlRig.RigUnit_SetTransform')
84 Вызывает self.assertIsInstance(node, unreal.RigVMNode)
```

<a id="sym-2108976"></a>

## test_create_node_invalid_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 86 · function

```
test_create_node_invalid_type(self)
```

AST · строки 86–90

```
87 Операция — """Ensures that creating a node with invalid type returns None."""
88 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
89 Записывает в result значение ControlRigTools.create_node(self.control_rig, graph, 'NonExistentRigUnit')
90 Вызывает self.assertIsNone(result)
```

<a id="sym-2108977"></a>

## test_list_nodes

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 92 · function

```
test_list_nodes(self)
```

AST · строки 92–96

```
93 Операция — """Ensures that we can list all nodes in a graph."""
94 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
95 Записывает в nodes значение ControlRigTools.list_nodes(self.control_rig, graph)
96 Вызывает self.assertGreaterEqual(len(nodes), 0)
```

<a id="sym-2108978"></a>

## test_delete_node

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 98 · function

```
test_delete_node(self)
```

AST · строки 98–105

```
99 Операция — """Ensures that we can delete a node from a graph."""
100 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
101 Записывает в node значение ControlRigTools.create_node(self.control_rig, graph, 'RigUnit_GetTransform')
102 Записывает в nodes_before значение len(ControlRigTools.list_nodes(self.control_rig, graph))
103 Вызывает ControlRigTools.delete_node(self.control_rig, graph, node)
104 Записывает в nodes_after значение len(ControlRigTools.list_nodes(self.control_rig, graph))
105 Вызывает self.assertEqual(nodes_after, nodes_before - 1)
```

<a id="sym-2108979"></a>

## test_get_set_node_position

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 107 · function

```
test_get_set_node_position(self)
```

AST · строки 107–120

```
108 Операция — """Ensures that we can get and set a node's position."""
109 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
110 Записывает в node значение ControlRigTools.create_node( self.control_rig, graph, 'RigUnit_GetTransform', position=unreal.Vector2D(100, 200))
113 Записывает в pos значение ControlRigTools.get_node_position(self.control_rig, node)
114 Вызывает self.assertAlmostEqual(pos.x, 100, places=1)
115 Вызывает self.assertAlmostEqual(pos.y, 200, places=1)
116 Вызывает ControlRigTools.set_node_position( self.control_rig, graph, node, unreal.Vector2D(300, 400))
118 Записывает в new_pos значение ControlRigTools.get_node_position(self.control_rig, node)
119 Вызывает self.assertAlmostEqual(new_pos.x, 300, places=1)
120 Вызывает self.assertAlmostEqual(new_pos.y, 400, places=1)
```

<a id="sym-2108980"></a>

## test_list_pins

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 122 · function

```
test_list_pins(self)
```

AST · строки 122–127

```
123 Операция — """Ensures that we can list all pins on a node."""
124 Записывает в graph значение ControlRigTools.get_forward_solve_graph(self.control_rig)
125 Записывает в node значение ControlRigTools.create_node(self.control_rig, graph, 'RigUnit_GetTransform')
126 Записывает в pins значение ControlRigTools.list_pins(self.control_rig, node)
127 Вызывает self.assertGreater(len(pins), 0)
```

<a id="sym-2108981"></a>

## test_add_bone

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 129 · function

```
test_add_bone(self)
```

AST · строки 129–133

```
130 Операция — """Ensures that we can add a bone to the hierarchy."""
131 Записывает в bone_key значение ControlRigTools.add_bone(self.control_rig, 'TestBone')
132 Вызывает self.assertEqual(bone_key.type, unreal.RigElementType.BONE)
133 Вызывает self.assertEqual(bone_key.name, 'TestBone')
```

<a id="sym-2108982"></a>

## test_add_null

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 135 · function

```
test_add_null(self)
```

AST · строки 135–139

```
136 Операция — """Ensures that we can add a null to the hierarchy."""
137 Записывает в null_key значение ControlRigTools.add_null(self.control_rig, 'TestNull')
138 Вызывает self.assertEqual(null_key.type, unreal.RigElementType.NULL)
139 Вызывает self.assertEqual(null_key.name, 'TestNull')
```

<a id="sym-2108983"></a>

## test_add_control

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 141 · function

```
test_add_control(self)
```

AST · строки 141–145

```
142 Операция — """Ensures that we can add a control to the hierarchy."""
143 Записывает в control_key значение ControlRigTools.add_control(self.control_rig, 'TestControl')
144 Вызывает self.assertEqual(control_key.type, unreal.RigElementType.CONTROL)
145 Вызывает self.assertEqual(control_key.name, 'TestControl')
```

<a id="sym-2108984"></a>

## test_add_element_bone

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 147 · function

```
test_add_element_bone(self)
```

AST · строки 147–150

```
148 Операция — """Ensures that we can add a bone using add_element."""
149 Записывает в bone_key значение ControlRigTools.add_element(self.control_rig, 'TestElementBone', 'bone')
150 Вызывает self.assertEqual(bone_key.type, unreal.RigElementType.BONE)
```

<a id="sym-2108985"></a>

## test_add_element_null

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 152 · function

```
test_add_element_null(self)
```

AST · строки 152–155

```
153 Операция — """Ensures that we can add a null using add_element."""
154 Записывает в null_key значение ControlRigTools.add_element(self.control_rig, 'TestElementNull', 'null')
155 Вызывает self.assertEqual(null_key.type, unreal.RigElementType.NULL)
```

<a id="sym-2108986"></a>

## test_add_element_invalid_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 157 · function

```
test_add_element_invalid_type(self)
```

AST · строки 157–160

```
158 Операция — """Ensures that add_element rejects 'control' type."""
159 Записывает в result значение ControlRigTools.add_element(self.control_rig, 'Test', 'control')
160 Вызывает self.assertEqual(result.name, '')
```

<a id="sym-2108987"></a>

## test_get_elements_all

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 162 · function

```
test_get_elements_all(self)
```

AST · строки 162–167

```
163 Операция — """Ensures that we can get all hierarchy elements."""
164 Вызывает ControlRigTools.add_bone(self.control_rig, 'Bone1')
165 Вызывает ControlRigTools.add_null(self.control_rig, 'Null1')
166 Записывает в elements значение ControlRigTools.get_elements(self.control_rig)
167 Вызывает self.assertGreaterEqual(len(elements), 2)
```

<a id="sym-2108988"></a>

## test_get_elements_by_type

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 169 · function

```
test_get_elements_by_type(self)
```

AST · строки 169–175

```
170 Операция — """Ensures that we can filter elements by type."""
171 Вызывает ControlRigTools.add_bone(self.control_rig, 'FilterBone')
172 Вызывает ControlRigTools.add_null(self.control_rig, 'FilterNull')
173 Записывает в bones значение ControlRigTools.get_elements(self.control_rig, unreal.RigElementType.BONE)
174 Цикл — for elem in bones
175   Вызывает self.assertEqual(elem.type, unreal.RigElementType.BONE)
```

<a id="sym-2108989"></a>

## test_get_all_bones

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 177 · function

```
test_get_all_bones(self)
```

AST · строки 177–182

```
178 Операция — """Ensures that get_all_bones returns only bones."""
179 Вызывает ControlRigTools.add_bone(self.control_rig, 'AllBone')
180 Записывает в bones значение ControlRigTools.get_all_bones(self.control_rig)
181 Записывает в elements значение ControlRigTools.get_elements(self.control_rig, unreal.RigElementType.BONE)
182 Вызывает self.assertEqual(len(bones), len(elements))
```

<a id="sym-2108990"></a>

## test_get_all_nulls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 184 · function

```
test_get_all_nulls(self)
```

AST · строки 184–189

```
185 Операция — """Ensures that get_all_nulls returns only nulls."""
186 Вызывает ControlRigTools.add_null(self.control_rig, 'AllNull')
187 Записывает в nulls значение ControlRigTools.get_all_nulls(self.control_rig)
188 Записывает в elements значение ControlRigTools.get_elements(self.control_rig, unreal.RigElementType.NULL)
189 Вызывает self.assertEqual(len(nulls), len(elements))
```

<a id="sym-2108991"></a>

## test_get_all_controls

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 191 · function

```
test_get_all_controls(self)
```

AST · строки 191–196

```
192 Операция — """Ensures that get_all_controls returns only controls."""
193 Вызывает ControlRigTools.add_control(self.control_rig, 'AllControl')
194 Записывает в controls значение ControlRigTools.get_all_controls(self.control_rig)
195 Записывает в elements значение ControlRigTools.get_elements(self.control_rig, unreal.RigElementType.CONTROL)
196 Вызывает self.assertEqual(len(controls), len(elements))
```

<a id="sym-2108992"></a>

## test_add_bone_with_parent

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 198 · function

```
test_add_bone_with_parent(self)
```

AST · строки 198–203

```
199 Операция — """Ensures that we can add a bone with a parent."""
200 Записывает в parent_key значение ControlRigTools.add_bone(self.control_rig, 'ParentBone')
201 Записывает в child_key значение ControlRigTools.add_bone(self.control_rig, 'ChildBone', parent=parent_key)
202 Записывает в found_parent значение ControlRigTools.get_parent(self.control_rig, child_key)
203 Вызывает self.assertEqual(found_parent.name, parent_key.name)
```

<a id="sym-2108993"></a>

## test_get_children

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 205 · function

```
test_get_children(self)
```

AST · строки 205–213

```
206 Операция — """Ensures that we can get children of an element."""
207 Записывает в parent_key значение ControlRigTools.add_bone(self.control_rig, 'ParentForChildren')
208 Вызывает ControlRigTools.add_bone(self.control_rig, 'Child1', parent=parent_key)
209 Вызывает ControlRigTools.add_bone(self.control_rig, 'Child2', parent=parent_key)
210 Записывает в children значение ControlRigTools.get_children(self.control_rig, parent_key)
211 Записывает в child_names значение [c.name for c in children]
212 Вызывает self.assertIn('Child1', child_names)
213 Вызывает self.assertIn('Child2', child_names)
```

<a id="sym-2108994"></a>

## test_get_set_global_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 215 · function

```
test_get_set_global_transform(self)
```

AST · строки 215–228

```
216 Операция — """Ensures that we can get and set global transforms."""
217 Записывает в bone_key значение ControlRigTools.add_bone(self.control_rig, 'TransformBone')
218 Записывает в initial_transform значение ControlRigTools.get_global_transform(self.control_rig, bone_key)
219 Вызывает self.assertIsInstance(initial_transform, unreal.Transform)
221 Записывает в new_transform значение unreal.Transform(unreal.Vector(100, 200, 300))
222 Вызывает ControlRigTools.set_global_transform( self.control_rig, bone_key, new_transform, initial=True)
224 Записывает в result_transform значение ControlRigTools.get_global_transform( self.control_rig, bone_key, initial=True)
226 Вызывает self.assertAlmostEqual(result_transform.translation.x, 100, places=1)
227 Вызывает self.assertAlmostEqual(result_transform.translation.y, 200, places=1)
228 Вызывает self.assertAlmostEqual(result_transform.translation.z, 300, places=1)
```

<a id="sym-2108995"></a>

## test_get_set_local_transform

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 230 · function

```
test_get_set_local_transform(self)
```

AST · строки 230–241

```
231 Операция — """Ensures that we can get and set local transforms."""
232 Записывает в bone_key значение ControlRigTools.add_bone(self.control_rig, 'LocalTransformBone')
233 Записывает в local_transform значение ControlRigTools.get_local_transform(self.control_rig, bone_key)
234 Вызывает self.assertIsInstance(local_transform, unreal.Transform)
236 Записывает в new_transform значение unreal.Transform(scale=unreal.Vector(2, 2, 2))
237 Вызывает ControlRigTools.set_local_transform( self.control_rig, bone_key, new_transform, initial=True)
239 Записывает в result_transform значение ControlRigTools.get_local_transform( self.control_rig, bone_key, initial=True)
241 Вызывает self.assertAlmostEqual(result_transform.scale3d.x, 2, places=1)
```

<a id="sym-2108996"></a>

## test_add_variable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 243 · function

```
test_add_variable(self)
```

AST · строки 243–248

```
244 Операция — """Ensures that we can add a member variable."""
245 Вызывает ControlRigTools.add_variable(self.control_rig, 'TestFloat', 'float')
246 Записывает в variables значение ControlRigTools.list_variables(self.control_rig)
247 Записывает в var_names значение [v.get_editor_property('name') for v in variables]
248 Вызывает self.assertIn('TestFloat', var_names)
```

<a id="sym-2108997"></a>

## test_list_variables

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 250 · function

```
test_list_variables(self)
```

AST · строки 250–253

```
251 Операция — """Ensures that we can list all member variables."""
252 Записывает в variables значение ControlRigTools.list_variables(self.control_rig)
253 Вызывает self.assertGreaterEqual(len(variables), 0)
```

<a id="sym-2108998"></a>

## test_get_variable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 255 · function

```
test_get_variable(self)
```

AST · строки 255–259

```
256 Операция — """Ensures that we can get a variable by name."""
257 Вызывает ControlRigTools.add_variable(self.control_rig, 'TestVector', '/Script/CoreUObject.Vector')
258 Записывает в var значение ControlRigTools.get_variable(self.control_rig, 'TestVector')
259 Вызывает self.assertEqual(var.get_editor_property('name'), 'TestVector')
```

<a id="sym-2108999"></a>

## test_get_variable_not_found

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 261 · function

```
test_get_variable_not_found(self)
```

AST · строки 261–264

```
262 Операция — """Ensures that getting a non-existent variable returns empty struct."""
263 Записывает в result значение ControlRigTools.get_variable(self.control_rig, 'NonExistentVar')
264 Вызывает self.assertEqual(result.name, '')
```

<a id="sym-2109000"></a>

## test_remove_variable

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Content/Python/animation_toolset/tests/test_control_rig_toolset.py, строка 266 · function

```
test_remove_variable(self)
```

AST · строки 266–275

```
267 Операция — """Ensures that we can remove a member variable."""
268 Вызывает ControlRigTools.add_variable(self.control_rig, 'ToBeRemoved', 'float')
269 Записывает в variables значение ControlRigTools.list_variables(self.control_rig)
270 Записывает в var_names значение [v.get_editor_property('name') for v in variables]
271 Вызывает self.assertIn('ToBeRemoved', var_names)
272 Вызывает ControlRigTools.remove_variable(self.control_rig, 'ToBeRemoved')
273 Записывает в variables значение ControlRigTools.list_variables(self.control_rig)
274 Записывает в var_names значение [v.get_editor_property('name') for v in variables]
275 Вызывает self.assertNotIn('ToBeRemoved', var_names)
```

