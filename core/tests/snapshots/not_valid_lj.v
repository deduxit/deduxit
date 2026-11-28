Module certificate'.
Definition p'4 : Prop := False.
Definition f'4 : ~ p'4 := fun x : p'4 => x.
Definition p'3 : Prop := True.
Definition t'3 : p'3 := I.
Definition p'2 : Prop := (p'3 -> p'4).
Definition f'2 : ~ p'2 := fun x : p'2 => f'4 (x t'3).
Definition p'1 : Prop := (p'4 \/ p'2).
Definition f'1 : ~ p'1 := fun x : p'1 => @or_ind p'4 p'2 False f'4 f'2 x.
End certificate'.

Lemma certificate : ~ (forall a b : Prop, (a \/ (b -> a))).
Proof.
  intro H. specialize (H False True).
  exact (certificate'.f'1 (H)).
Qed.
