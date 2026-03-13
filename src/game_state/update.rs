use crate::entities::*;
use crate::game_state::state::{GameEvent, MainState};
use crate::map::GRID_SIZE;

pub fn update_all_entities(state: &mut MainState, dt: f32) -> Vec<GameEvent> {
    let mut events = Vec::new();
    if state.is_game_over {
        return events;
    }

    for tower in &mut state.towers {
        tower.cooldown -= dt;

        if tower.cooldown <= 0.001 {
            let stats = tower.t_type.stats(tower.level);
            let tx = tower.x + GRID_SIZE / 2.0;
            let ty = tower.y + GRID_SIZE / 2.0;
            let level_mult = 1.0 + (tower.level as f32 - 1.0).powf(0.65) * 0.45;

            if tower.t_type == TowerType::Splash {
                let mut hit = false;
                for e in &mut state.enemies {
                    let d = ((e.x - tx).powi(2) + (e.y - ty).powi(2)).sqrt();
                    if d <= stats.range + 5.0 {
                        e.health -= 40.0 * level_mult * tower.t_type.damage_multiplier(e.e_type);
                        hit = true;
                    }
                }
                if hit {
                    tower.cooldown = 1.0 / stats.fire_rate;
                    events.push(GameEvent::Shoot(TowerType::Splash));
                }
            } else {
                let mut target_data = None;
                for e in &state.enemies {
                    let d = ((e.x - tx).powi(2) + (e.y - ty).powi(2)).sqrt();
                    if d <= stats.range + 5.0 {
                        target_data = Some((e.x, e.y));
                        break;
                    }
                }

                if let Some((ex, ey)) = target_data {
                    let dmg = if tower.t_type == TowerType::Sniper {
                        110.0
                    } else {
                        22.0
                    };
                    state.projectiles.push(Projectile {
                        x: tx,
                        y: ty,
                        target_x: ex,
                        target_y: ey,
                        damage: dmg * level_mult,
                        source_tower_type: tower.t_type,
                    });
                    tower.cooldown = 1.0 / stats.fire_rate;
                    events.push(GameEvent::Shoot(tower.t_type));
                }
            }
        }
    }

    state.projectiles.retain_mut(|p| {
        let dx = p.target_x - p.x;
        let dy = p.target_y - p.y;
        let dist = (dx.powi(2) + dy.powi(2)).sqrt();
        let travel = 500.0 * dt;

        if dist <= travel {
            if let Some(e) = state
                .enemies
                .iter_mut()
                .find(|e| ((e.x - p.target_x).powi(2) + (e.y - p.target_y).powi(2)).sqrt() < 50.0)
            {
                e.health -= p.damage * p.source_tower_type.damage_multiplier(e.e_type);
                events.push(GameEvent::EnemyHit);
            }
            false
        } else {
            p.x += (dx / dist) * travel;
            p.y += (dy / dist) * travel;
            true
        }
    });

    for enemy in &mut state.enemies {
        if enemy.path_index < state.map.path.len() {
            let target = state.map.path[enemy.path_index];
            let dx = target.0 - enemy.x;
            let dy = target.1 - enemy.y;
            let dist = (dx.powi(2) + dy.powi(2)).sqrt();
            if dist < enemy.speed * dt {
                enemy.path_index += 1;
            } else if dist > 0.0 {
                enemy.x += (dx / dist) * enemy.speed * dt;
                enemy.y += (dy / dist) * enemy.speed * dt;
            }
        }
    }

    state.enemies.retain(|e| {
        let is_at_end = e.path_index >= state.map.path.len();
        if is_at_end {
            state.health = state.health.saturating_sub(1);
        }
        let is_dead = e.health <= 0.0;
        if is_dead && !is_at_end {
            state.gold += 15;
            events.push(GameEvent::EnemyDied);
        }
        !is_at_end && !is_dead
    });

    if state.health == 0 && !state.is_game_over {
        state.is_game_over = true;
        events.push(GameEvent::GameOver);
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::difficulty::Difficulty;
    use crate::map::GameMap;
    use std::collections::HashMap;

    fn setup_test_state() -> MainState {
        let mut map = GameMap::new();
        map.path = vec![(0.0, 0.0), (1000.0, 1000.0)];

        MainState {
            map,
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            gold: 500,
            health: 20,
            wave: 0,
            wave_spawn_timer: 0.0,
            enemies_to_spawn: 0,
            selected_type: TowerType::Basic,
            cursor_pos: [0.0, 0.0],
            is_game_over: false,
            difficulty: Difficulty::Medium,
            audio_cache: HashMap::new(),
        }
    }

    #[test]
    fn test_sniper_still_shoots_projectile() {
        let mut state = setup_test_state();
        let t_x = 100.0;
        let t_y = 100.0;
        let grid_half = GRID_SIZE / 2.0;

        state.towers.push(Tower {
            x: t_x,
            y: t_y,
            cooldown: 0.0,
            t_type: TowerType::Sniper,
            level: 1,
        });

        state.enemies.push(Enemy {
            x: t_x + grid_half + 100.0,
            y: t_y + grid_half + 100.0,
            health: 10000.0,
            max_health: 10000.0,
            path_index: 1,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });

        update_all_entities(&mut state, 0.1);

        assert_eq!(
            state.projectiles.len(),
            1,
            "Sniper powinien stworzyć pocisk. Cooldown: {}, HP: {}",
            state.towers[0].cooldown,
            state.enemies[0].health
        );
    }

    #[test]
    fn test_splash_aura_logic() {
        let mut state = setup_test_state();
        state.towers.push(Tower {
            x: 100.0,
            y: 100.0,
            cooldown: 0.0,
            t_type: TowerType::Splash,
            level: 1,
        });
        state.enemies.push(Enemy {
            x: 100.0,
            y: 100.0,
            health: 100.0,
            max_health: 100.0,
            path_index: 1,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });
        update_all_entities(&mut state, 0.1);
        assert!(state.enemies[0].health < 100.0);
    }

    #[test]
    fn test_enemy_retention_logic() {
        let mut state = setup_test_state();
        state.enemies.push(Enemy {
            x: 100.0,
            y: 100.0,
            health: 100.0,
            max_health: 100.0,
            path_index: 1,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });
        update_all_entities(&mut state, 0.1);
        assert_eq!(state.enemies.len(), 1);
    }

    #[test]
    fn test_tower_cooldown_subtraction() {
        let mut state = setup_test_state();
        state.towers.push(Tower {
            x: 0.0,
            y: 0.0,
            cooldown: 1.0,
            t_type: TowerType::Basic,
            level: 1,
        });
        update_all_entities(&mut state, 0.1);
        assert!(state.towers[0].cooldown < 1.0);
    }

    #[test]
    fn test_projectile_movement_to_target() {
        let mut state = setup_test_state();
        state.projectiles.push(Projectile {
            x: 0.0,
            y: 0.0,
            target_x: 100.0,
            target_y: 100.0,
            damage: 10.0,
            source_tower_type: TowerType::Basic,
        });
        update_all_entities(&mut state, 0.1);
        assert!(state.projectiles[0].x > 0.0);
    }
}