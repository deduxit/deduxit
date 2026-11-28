Module certificate'.
Definition p'3 : Prop := False.
Definition f'3 : ~ p'3 := fun x : p'3 => x.
Definition p'2 : Prop := True.
Definition t'2 : p'2 := I.
Definition p'1 : Prop := (p'3 -> p'2).
Definition t'1 : p'1 := fun _ : p'3 => t'2.
End certificate'.

Lemma certificate : ~ (forall a b : Prop, (a -> b) -> b -> a).
Proof.
  intro H. specialize (H False True).
  exact (certificate'.f'3 (H certificate'.t'1 certificate'.t'2)).
Qed.
