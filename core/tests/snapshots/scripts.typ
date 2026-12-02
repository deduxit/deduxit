#import "@preview/curryst:0.6.0": prooftree, rule
#set page(width: auto, height: auto, margin: 5pt)

#prooftree(
  rule(
    name: $⅋$,
    rule(
      name: $⅋$,
      rule(
        name: $⊗$,
        rule(
          name: $⊗$,
          rule(name: $"ax"$, $⊢ A^(2)""^⊥, A^(2)""$),
          rule(name: $"ax"$, $⊢ p_(12)^⊥, p_(12)$),
          $⊢ p_(12)^⊥, A^(2)""^⊥, A^(2)"" ⊗ p_(12)$,
        ),
        rule(
          name: $⊗$,
          rule(
            name: $⊗$,
            rule(name: $"ax"$, $⊢ italic("foo")_(1)italic("bar")^⊥, italic("foo")_(1)italic("bar")$),
            rule(name: $"ax"$, $⊢ x_(i j)^⊥, x_(i j)$),
            $⊢ x_(i j)^⊥, italic("foo")_(1)italic("bar")^⊥, italic("foo")_(1)italic("bar") ⊗ x_(i j)$,
          ),
          rule(name: $"ax"$, $⊢ x_(1)^(2)""_(3)^⊥, x_(1)^(2)""_(3)$),
          $⊢ x_(i j)^⊥, italic("foo")_(1)italic("bar")^⊥, x_(1)^(2)""_(3)^⊥, (italic("foo")_(1)italic("bar") ⊗ x_(i j)) ⊗ x_(1)^(2)""_(3)$,
        ),
        $⊢ p_(12)^⊥, A^(2)""^⊥, x_(i j)^⊥, italic("foo")_(1)italic("bar")^⊥, x_(1)^(2)""_(3)^⊥, (A^(2)"" ⊗ p_(12)) ⊗ ((italic("foo")_(1)italic("bar") ⊗ x_(i j)) ⊗ x_(1)^(2)""_(3))$,
      ),
      $⊢ p_(12)^⊥, A^(2)""^⊥, x_(i j)^⊥ ⅋ italic("foo")_(1)italic("bar")^⊥, x_(1)^(2)""_(3)^⊥, (A^(2)"" ⊗ p_(12)) ⊗ ((italic("foo")_(1)italic("bar") ⊗ x_(i j)) ⊗ x_(1)^(2)""_(3))$,
    ),
    $⊢ p_(12)^⊥ ⅋ A^(2)""^⊥, x_(i j)^⊥ ⅋ italic("foo")_(1)italic("bar")^⊥, x_(1)^(2)""_(3)^⊥, (A^(2)"" ⊗ p_(12)) ⊗ ((italic("foo")_(1)italic("bar") ⊗ x_(i j)) ⊗ x_(1)^(2)""_(3))$,
  ),
)
